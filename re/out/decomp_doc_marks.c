=== FUN_1400d0640 1400d0640

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d0640(longlong param_1,undefined8 param_2)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  undefined8 uVar9;
  longlong lVar10;
  ulonglong uVar11;
  undefined4 uVar12;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined4 extraout_XMM0_Da_01;
  undefined1 auStack_218 [32];
  undefined4 local_1f8;
  longlong *local_1e8;
  longlong *local_1e0;
  undefined4 local_1d8;
  longlong *local_1d0;
  longlong *local_1c8;
  undefined8 *local_1c0;
  longlong local_1b8 [5];
  undefined **local_190;
  longlong lStack_188;
  longlong *local_180;
  undefined **local_170;
  undefined8 uStack_168;
  longlong *local_160;
  undefined8 uStack_158;
  undefined8 local_150;
  undefined1 local_148 [48];
  longlong *local_118;
  longlong *local_110;
  longlong *local_f8;
  ulonglong *local_f0;
  int *local_e0;
  ulonglong local_c8;
  ulonglong local_c0;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_218;
  uVar11 = 0;
  local_1d8 = 0;
  if (*(longlong *)(param_1 + 0x1e8) != *(longlong *)(param_1 + 0x1f0)) {
    FUN_1400648d0();
    *(undefined8 *)(param_1 + 0x1f0) = *(undefined8 *)(param_1 + 0x1e8);
  }
  if (*(int *)(*(longlong *)(param_1 + 0x180) + 4) < 1) {
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1e8 = *(longlong **)(param_1 + 0x180);
    plVar4 = *(longlong **)(param_1 + 0x188);
    local_1e0 = plVar4;
    if (plVar4 == (longlong *)0x0) {
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterNoteWidthUmiguri::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterNoteWidthUmiguri::vftable;
      LOCK();
      plVar6 = plVar4 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    FUN_140065950(local_1b8 + 5,lStack_188 + 0x328,param_1 + 0x1e8);
    plVar4 = local_180;
    if (local_180 != (longlong *)0x0) {
      LOCK();
      plVar6 = local_180 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_180)(local_180);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
  }
  if (*(longlong *)(param_1 + 0x188) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_1e8 = *(longlong **)(param_1 + 0x180);
  plVar4 = *(longlong **)(param_1 + 0x188);
  local_1e0 = plVar4;
  if (plVar4 == (longlong *)0x0) {
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterInvalidLong::vftable;
  }
  else {
    LOCK();
    *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
    UNLOCK();
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterInvalidLong::vftable;
    LOCK();
    plVar6 = plVar4 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  plVar4 = *(longlong **)(lStack_188 + 0x330);
  plVar7 = local_180;
  for (plVar6 = *(longlong **)(lStack_188 + 0x328); local_180 = plVar7, plVar6 != plVar4;
      plVar6 = plVar6 + 2) {
    FUN_140067370(local_1b8 + 5,*plVar6 + 0x58,param_1 + 0x1e8,*(undefined4 *)(*plVar6 + 0x4c));
    plVar7 = local_180;
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar4 = plVar7 + 1;
    lVar5 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  if (*(longlong *)(param_1 + 0x188) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_1e8 = *(longlong **)(param_1 + 0x180);
  plVar4 = *(longlong **)(param_1 + 0x188);
  local_1e0 = plVar4;
  if (plVar4 == (longlong *)0x0) {
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterOverlappedTap::vftable;
  }
  else {
    LOCK();
    *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
    UNLOCK();
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterOverlappedTap::vftable;
    LOCK();
    plVar6 = plVar4 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  uVar12 = FUN_140065c20(local_1b8 + 5,param_1 + 0x1e8);
  plVar4 = local_180;
  if (local_180 != (longlong *)0x0) {
    LOCK();
    plVar6 = local_180 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      uVar12 = (**(code **)*local_180)(local_180);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        uVar12 = (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  if (*(char *)(*(longlong *)(param_1 + 0x180) + 0xc) != '\0') {
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1e8 = *(longlong **)(param_1 + 0x180);
    plVar4 = *(longlong **)(param_1 + 0x188);
    local_1e0 = plVar4;
    if (plVar4 == (longlong *)0x0) {
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterOutOfFieldUnplayable::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterOutOfFieldUnplayable::vftable;
      LOCK();
      plVar6 = plVar4 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    uVar12 = FUN_140067840(local_1b8 + 5,param_1 + 0x1e8);
    if (local_180 != (longlong *)0x0) {
      LOCK();
      plVar4 = local_180 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        uVar12 = (**(code **)*local_180)(local_180);
        LOCK();
        piVar1 = (int *)((longlong)local_180 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          uVar12 = (**(code **)(*local_180 + 8))(local_180);
        }
      }
    }
  }
  if (*(longlong *)(param_1 + 0x1e8) == *(longlong *)(param_1 + 0x1f0)) {
    if (*(longlong *)(*(longlong *)(param_1 + 0x180) + 0x110) == 0) {
      plVar4 = (longlong *)FUN_1400c0ae0(uVar12,&local_1e8,0x161);
      puVar8 = (undefined8 *)FUN_1400f3188(0x18);
      if (puVar8 == (undefined8 *)0x0) {
        puVar8 = (undefined8 *)0x0;
        uVar12 = extraout_XMM0_Da_00;
      }
      else {
        *puVar8 = 0;
        puVar8[1] = 0;
        puVar8[2] = 0;
        puVar8[1] = 0;
        *(undefined4 *)(puVar8 + 2) = 1;
        local_1c0 = puVar8;
        uVar9 = FUN_14029d840(&DAT_14039342c);
        *puVar8 = uVar9;
        uVar12 = extraout_XMM0_Da_01;
      }
      local_1c0 = puVar8;
      if (puVar8 == (undefined8 *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_14029d830(0x8007000e);
      }
      plVar6 = (longlong *)FUN_1400c0ae0(uVar12,local_1b8,0x160);
      lVar5 = *plVar6;
      local_1d0 = (longlong *)0x0;
      plVar6 = (longlong *)FUN_1400f3188(0x18);
      local_1c8 = plVar6;
      if (plVar6 == (longlong *)0x0) {
        plVar6 = (longlong *)0x0;
      }
      else {
        *plVar6 = 0;
        plVar6[1] = 0;
        plVar6[2] = 0;
        plVar6[1] = 0;
        *(undefined4 *)(plVar6 + 2) = 1;
        lVar10 = Ordinal_2(lVar5);
        *plVar6 = lVar10;
        if ((lVar10 == 0) && (lVar5 != 0)) {
                    /* WARNING: Subroutine does not return */
          FUN_14029d830(0x8007000e);
        }
      }
      local_1d0 = plVar6;
      if (plVar6 != (longlong *)0x0) {
        local_1d8 = 4;
        local_1c8 = (longlong *)FUN_1400f3188();
        if (local_1c8 == (longlong *)0x0) {
          plVar6 = (longlong *)0x0;
        }
        else {
          *local_1c8 = 0;
          local_1c8[1] = 0;
          local_1c8[2] = 0;
          plVar6 = (longlong *)FUN_140039600(local_1c8,&local_1d0,&local_1c0);
        }
        if (plVar6 != (longlong *)0x0) {
          FUN_140039760(&local_1d0);
          lVar5 = *plVar6;
          local_1c8 = (longlong *)0x0;
          local_1d0 = plVar6;
          if ((*(longlong **)(*plVar4 + -0x18) == (longlong *)0x0) ||
             (plVar6 = (longlong *)(**(code **)(**(longlong **)(*plVar4 + -0x18) + 0x20))(),
             plVar6 == (longlong *)0x0)) {
            plVar6 = (longlong *)FUN_140101490();
            plVar6 = (longlong *)(**(code **)(*plVar6 + 0x20))(plVar6);
          }
          if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          lVar10 = (**(code **)(*plVar6 + 0x18))();
          local_1c8 = (longlong *)(lVar10 + 0x18);
          local_1d8 = 0xc;
          local_1f8 = *(undefined4 *)(*plVar4 + -0x10);
          if (lVar5 != 0) {
            uVar11 = 0xffffffffffffffff;
            do {
              uVar11 = uVar11 + 1;
            } while (*(short *)(lVar5 + uVar11 * 2) != 0);
          }
          FUN_140008be0(&local_1c8,lVar5,uVar11 & 0xffffffff);
          plVar6 = local_1c8;
          FUN_140100198(local_1c8,0x80000030,0);
          LOCK();
          plVar4 = plVar6 + -1;
          lVar5 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar5 < 2) {
            (**(code **)(*(longlong *)plVar6[-3] + 8))();
          }
          FUN_140039760(&local_1d0);
          LOCK();
          piVar1 = (int *)(local_1b8[0] + -8);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(**(longlong **)(local_1b8[0] + -0x18) + 8))();
          }
          FUN_140039760(&local_1c0);
          LOCK();
          plVar4 = local_1e8 + -1;
          lVar5 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar5 < 2) {
            (**(code **)(*(longlong *)local_1e8[-3] + 8))();
          }
          FUN_1400d0090(param_1);
          return 0;
        }
      }
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    FUN_1402d2e00(local_148,0,0xf8);
    FUN_140046310(local_148);
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    uStack_168 = *(undefined8 *)(param_1 + 0x180);
    plVar4 = *(longlong **)(param_1 + 0x188);
    local_170 = ChuniChartUgcExporter::vftable;
    local_160 = plVar4;
    if (plVar4 == (longlong *)0x0) {
      uStack_158 = 0;
      local_150 = 0;
    }
    else {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      uStack_158 = 0;
      local_150 = 0;
      LOCK();
      plVar6 = plVar4 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    cVar3 = FUN_14007a180(&local_170,local_148);
    if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
      FUN_14012d570(0,0);
    }
    local_1e8 = local_1b8 + 1;
    local_1b8[2] = 0;
    local_1b8[3] = 0;
    local_1b8[4] = 7;
    local_1b8[1] = 0;
    local_1d8 = 0x20;
    local_190 = (undefined **)0x0;
    lStack_188 = 0;
    local_180 = (longlong *)0x0;
    if ((((byte)local_c0 & 0x22) == 2) || (uVar11 = *local_f0, uVar11 == 0)) {
      if (((local_c0 & 4) == 0) && (*local_f8 != 0)) {
        lVar5 = *local_118;
        lVar10 = ((longlong)*local_e0 * 2 - lVar5) + *local_f8 >> 1;
      }
      else {
        lVar10 = 0;
        lVar5 = 0;
      }
    }
    else {
      lVar5 = *local_110;
      if (uVar11 < local_c8) {
        uVar11 = local_c8;
      }
      lVar10 = (longlong)(uVar11 - lVar5) >> 1;
    }
    if (lVar5 != 0) {
      FUN_14000cf80(local_1b8 + 1,lVar5,lVar10);
    }
    uVar9 = FUN_1400038d0(local_1b8 + 5,local_1b8 + 1);
    FUN_140033ea0(param_2,uVar9);
    FUN_140003430(local_1b8 + 5);
    plVar4 = local_160;
    if (local_160 != (longlong *)0x0) {
      LOCK();
      plVar6 = local_160 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_160)(local_160);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    FUN_140043bf0(local_148);
    uVar9 = 1;
  }
  else {
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      lVar5 = 0;
    }
    else {
      lVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    plVar4 = (longlong *)(lVar5 + 0x6d90);
    *(longlong *)(lVar5 + 0x7270) = param_1;
    FUN_1400b3a40(*(longlong *)(param_1 + 0x1e8),*(longlong *)(param_1 + 0x1f0),
                  (*(longlong *)(param_1 + 0x1f0) - *(longlong *)(param_1 + 0x1e8)) / 0x18,plVar4);
    FUN_1400b23c0(plVar4);
    (**(code **)(*plVar4 + 0x448))(plVar4,1,0);
    FUN_1400fed54(plVar4);
    uVar12 = FUN_1401643b8(param_1,0,0x7002,0);
    plVar4 = (longlong *)FUN_1400c0ae0(uVar12,local_1b8,0x162);
    plVar6 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Da,&local_1c0,0x160);
    local_1d0 = (longlong *)0x0;
    if ((*(longlong **)(*plVar6 + -0x18) == (longlong *)0x0) ||
       (plVar7 = (longlong *)(**(code **)(**(longlong **)(*plVar6 + -0x18) + 0x20))(),
       plVar7 == (longlong *)0x0)) {
      plVar7 = (longlong *)FUN_140101490();
      plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
    }
    if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    lVar5 = (**(code **)(*plVar7 + 0x18))();
    local_1d0 = (longlong *)(lVar5 + 0x18);
    local_1d8 = 1;
    local_1f8 = 2;
    FUN_140008be0(&local_1d0,*plVar6,*(undefined4 *)(*plVar6 + -0x10),&DAT_1403484c8);
    plVar6 = local_1d0;
    local_1c8 = (longlong *)0x0;
    if (((longlong *)local_1d0[-3] == (longlong *)0x0) ||
       (plVar7 = (longlong *)(**(code **)(*(longlong *)local_1d0[-3] + 0x20))(),
       plVar7 == (longlong *)0x0)) {
      plVar7 = (longlong *)FUN_140101490();
      plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
    }
    if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    lVar5 = (**(code **)(*plVar7 + 0x18))();
    local_1c8 = (longlong *)(lVar5 + 0x18);
    local_1d8 = 3;
    local_1f8 = *(undefined4 *)(*plVar4 + -0x10);
    FUN_140008be0(&local_1c8,plVar6,(int)plVar6[-2]);
    plVar7 = local_1c8;
    FUN_140100198(local_1c8,0x80000030,0);
    LOCK();
    plVar4 = plVar7 + -1;
    lVar5 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar5 < 2) {
      (**(code **)(*(longlong *)plVar7[-3] + 8))();
    }
    LOCK();
    plVar4 = plVar6 + -1;
    lVar5 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar5 < 2) {
      (**(code **)(*(longlong *)plVar6[-3] + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_1c0 + -1);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(*(longlong *)local_1c0[-3] + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_1b8[0] + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_1b8[0] + -0x18) + 8))();
    }
    uVar9 = 0;
  }
  return uVar9;
}


=== FUN_1400d0640 1400d0640

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d0640(longlong param_1,undefined8 param_2)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  undefined8 uVar9;
  longlong lVar10;
  ulonglong uVar11;
  undefined4 uVar12;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined4 extraout_XMM0_Da_01;
  undefined1 auStack_218 [32];
  undefined4 local_1f8;
  longlong *local_1e8;
  longlong *local_1e0;
  undefined4 local_1d8;
  longlong *local_1d0;
  longlong *local_1c8;
  undefined8 *local_1c0;
  longlong local_1b8 [5];
  undefined **local_190;
  longlong lStack_188;
  longlong *local_180;
  undefined **local_170;
  undefined8 uStack_168;
  longlong *local_160;
  undefined8 uStack_158;
  undefined8 local_150;
  undefined1 local_148 [48];
  longlong *local_118;
  longlong *local_110;
  longlong *local_f8;
  ulonglong *local_f0;
  int *local_e0;
  ulonglong local_c8;
  ulonglong local_c0;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_218;
  uVar11 = 0;
  local_1d8 = 0;
  if (*(longlong *)(param_1 + 0x1e8) != *(longlong *)(param_1 + 0x1f0)) {
    FUN_1400648d0();
    *(undefined8 *)(param_1 + 0x1f0) = *(undefined8 *)(param_1 + 0x1e8);
  }
  if (*(int *)(*(longlong *)(param_1 + 0x180) + 4) < 1) {
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1e8 = *(longlong **)(param_1 + 0x180);
    plVar4 = *(longlong **)(param_1 + 0x188);
    local_1e0 = plVar4;
    if (plVar4 == (longlong *)0x0) {
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterNoteWidthUmiguri::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterNoteWidthUmiguri::vftable;
      LOCK();
      plVar6 = plVar4 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    FUN_140065950(local_1b8 + 5,lStack_188 + 0x328,param_1 + 0x1e8);
    plVar4 = local_180;
    if (local_180 != (longlong *)0x0) {
      LOCK();
      plVar6 = local_180 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_180)(local_180);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
  }
  if (*(longlong *)(param_1 + 0x188) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_1e8 = *(longlong **)(param_1 + 0x180);
  plVar4 = *(longlong **)(param_1 + 0x188);
  local_1e0 = plVar4;
  if (plVar4 == (longlong *)0x0) {
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterInvalidLong::vftable;
  }
  else {
    LOCK();
    *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
    UNLOCK();
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterInvalidLong::vftable;
    LOCK();
    plVar6 = plVar4 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  plVar4 = *(longlong **)(lStack_188 + 0x330);
  plVar7 = local_180;
  for (plVar6 = *(longlong **)(lStack_188 + 0x328); local_180 = plVar7, plVar6 != plVar4;
      plVar6 = plVar6 + 2) {
    FUN_140067370(local_1b8 + 5,*plVar6 + 0x58,param_1 + 0x1e8,*(undefined4 *)(*plVar6 + 0x4c));
    plVar7 = local_180;
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar4 = plVar7 + 1;
    lVar5 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  if (*(longlong *)(param_1 + 0x188) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_1e8 = *(longlong **)(param_1 + 0x180);
  plVar4 = *(longlong **)(param_1 + 0x188);
  local_1e0 = plVar4;
  if (plVar4 == (longlong *)0x0) {
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterOverlappedTap::vftable;
  }
  else {
    LOCK();
    *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
    UNLOCK();
    FUN_140064d90(local_1b8 + 5,&local_1e8);
    local_190 = ChuniChartProofreadFilterOverlappedTap::vftable;
    LOCK();
    plVar6 = plVar4 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  uVar12 = FUN_140065c20(local_1b8 + 5,param_1 + 0x1e8);
  plVar4 = local_180;
  if (local_180 != (longlong *)0x0) {
    LOCK();
    plVar6 = local_180 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      uVar12 = (**(code **)*local_180)(local_180);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        uVar12 = (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  if (*(char *)(*(longlong *)(param_1 + 0x180) + 0xc) != '\0') {
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1e8 = *(longlong **)(param_1 + 0x180);
    plVar4 = *(longlong **)(param_1 + 0x188);
    local_1e0 = plVar4;
    if (plVar4 == (longlong *)0x0) {
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterOutOfFieldUnplayable::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      FUN_140064d90(local_1b8 + 5,&local_1e8);
      local_190 = ChuniChartProofreadFilterOutOfFieldUnplayable::vftable;
      LOCK();
      plVar6 = plVar4 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    uVar12 = FUN_140067840(local_1b8 + 5,param_1 + 0x1e8);
    if (local_180 != (longlong *)0x0) {
      LOCK();
      plVar4 = local_180 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        uVar12 = (**(code **)*local_180)(local_180);
        LOCK();
        piVar1 = (int *)((longlong)local_180 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          uVar12 = (**(code **)(*local_180 + 8))(local_180);
        }
      }
    }
  }
  if (*(longlong *)(param_1 + 0x1e8) == *(longlong *)(param_1 + 0x1f0)) {
    if (*(longlong *)(*(longlong *)(param_1 + 0x180) + 0x110) == 0) {
      plVar4 = (longlong *)FUN_1400c0ae0(uVar12,&local_1e8,0x161);
      puVar8 = (undefined8 *)FUN_1400f3188(0x18);
      if (puVar8 == (undefined8 *)0x0) {
        puVar8 = (undefined8 *)0x0;
        uVar12 = extraout_XMM0_Da_00;
      }
      else {
        *puVar8 = 0;
        puVar8[1] = 0;
        puVar8[2] = 0;
        puVar8[1] = 0;
        *(undefined4 *)(puVar8 + 2) = 1;
        local_1c0 = puVar8;
        uVar9 = FUN_14029d840(&DAT_14039342c);
        *puVar8 = uVar9;
        uVar12 = extraout_XMM0_Da_01;
      }
      local_1c0 = puVar8;
      if (puVar8 == (undefined8 *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_14029d830(0x8007000e);
      }
      plVar6 = (longlong *)FUN_1400c0ae0(uVar12,local_1b8,0x160);
      lVar5 = *plVar6;
      local_1d0 = (longlong *)0x0;
      plVar6 = (longlong *)FUN_1400f3188(0x18);
      local_1c8 = plVar6;
      if (plVar6 == (longlong *)0x0) {
        plVar6 = (longlong *)0x0;
      }
      else {
        *plVar6 = 0;
        plVar6[1] = 0;
        plVar6[2] = 0;
        plVar6[1] = 0;
        *(undefined4 *)(plVar6 + 2) = 1;
        lVar10 = Ordinal_2(lVar5);
        *plVar6 = lVar10;
        if ((lVar10 == 0) && (lVar5 != 0)) {
                    /* WARNING: Subroutine does not return */
          FUN_14029d830(0x8007000e);
        }
      }
      local_1d0 = plVar6;
      if (plVar6 != (longlong *)0x0) {
        local_1d8 = 4;
        local_1c8 = (longlong *)FUN_1400f3188();
        if (local_1c8 == (longlong *)0x0) {
          plVar6 = (longlong *)0x0;
        }
        else {
          *local_1c8 = 0;
          local_1c8[1] = 0;
          local_1c8[2] = 0;
          plVar6 = (longlong *)FUN_140039600(local_1c8,&local_1d0,&local_1c0);
        }
        if (plVar6 != (longlong *)0x0) {
          FUN_140039760(&local_1d0);
          lVar5 = *plVar6;
          local_1c8 = (longlong *)0x0;
          local_1d0 = plVar6;
          if ((*(longlong **)(*plVar4 + -0x18) == (longlong *)0x0) ||
             (plVar6 = (longlong *)(**(code **)(**(longlong **)(*plVar4 + -0x18) + 0x20))(),
             plVar6 == (longlong *)0x0)) {
            plVar6 = (longlong *)FUN_140101490();
            plVar6 = (longlong *)(**(code **)(*plVar6 + 0x20))(plVar6);
          }
          if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
            FUN_140005e10(0x80004005);
          }
          lVar10 = (**(code **)(*plVar6 + 0x18))();
          local_1c8 = (longlong *)(lVar10 + 0x18);
          local_1d8 = 0xc;
          local_1f8 = *(undefined4 *)(*plVar4 + -0x10);
          if (lVar5 != 0) {
            uVar11 = 0xffffffffffffffff;
            do {
              uVar11 = uVar11 + 1;
            } while (*(short *)(lVar5 + uVar11 * 2) != 0);
          }
          FUN_140008be0(&local_1c8,lVar5,uVar11 & 0xffffffff);
          plVar6 = local_1c8;
          FUN_140100198(local_1c8,0x80000030,0);
          LOCK();
          plVar4 = plVar6 + -1;
          lVar5 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar5 < 2) {
            (**(code **)(*(longlong *)plVar6[-3] + 8))();
          }
          FUN_140039760(&local_1d0);
          LOCK();
          piVar1 = (int *)(local_1b8[0] + -8);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(**(longlong **)(local_1b8[0] + -0x18) + 8))();
          }
          FUN_140039760(&local_1c0);
          LOCK();
          plVar4 = local_1e8 + -1;
          lVar5 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar5 < 2) {
            (**(code **)(*(longlong *)local_1e8[-3] + 8))();
          }
          FUN_1400d0090(param_1);
          return 0;
        }
      }
                    /* WARNING: Subroutine does not return */
      FUN_14029d830(0x8007000e);
    }
    FUN_1402d2e00(local_148,0,0xf8);
    FUN_140046310(local_148);
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    uStack_168 = *(undefined8 *)(param_1 + 0x180);
    plVar4 = *(longlong **)(param_1 + 0x188);
    local_170 = ChuniChartUgcExporter::vftable;
    local_160 = plVar4;
    if (plVar4 == (longlong *)0x0) {
      uStack_158 = 0;
      local_150 = 0;
    }
    else {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      uStack_158 = 0;
      local_150 = 0;
      LOCK();
      plVar6 = plVar4 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    cVar3 = FUN_14007a180(&local_170,local_148);
    if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
      FUN_14012d570(0,0);
    }
    local_1e8 = local_1b8 + 1;
    local_1b8[2] = 0;
    local_1b8[3] = 0;
    local_1b8[4] = 7;
    local_1b8[1] = 0;
    local_1d8 = 0x20;
    local_190 = (undefined **)0x0;
    lStack_188 = 0;
    local_180 = (longlong *)0x0;
    if ((((byte)local_c0 & 0x22) == 2) || (uVar11 = *local_f0, uVar11 == 0)) {
      if (((local_c0 & 4) == 0) && (*local_f8 != 0)) {
        lVar5 = *local_118;
        lVar10 = ((longlong)*local_e0 * 2 - lVar5) + *local_f8 >> 1;
      }
      else {
        lVar10 = 0;
        lVar5 = 0;
      }
    }
    else {
      lVar5 = *local_110;
      if (uVar11 < local_c8) {
        uVar11 = local_c8;
      }
      lVar10 = (longlong)(uVar11 - lVar5) >> 1;
    }
    if (lVar5 != 0) {
      FUN_14000cf80(local_1b8 + 1,lVar5,lVar10);
    }
    uVar9 = FUN_1400038d0(local_1b8 + 5,local_1b8 + 1);
    FUN_140033ea0(param_2,uVar9);
    FUN_140003430(local_1b8 + 5);
    plVar4 = local_160;
    if (local_160 != (longlong *)0x0) {
      LOCK();
      plVar6 = local_160 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_160)(local_160);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    FUN_140043bf0(local_148);
    uVar9 = 1;
  }
  else {
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      lVar5 = 0;
    }
    else {
      lVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    plVar4 = (longlong *)(lVar5 + 0x6d90);
    *(longlong *)(lVar5 + 0x7270) = param_1;
    FUN_1400b3a40(*(longlong *)(param_1 + 0x1e8),*(longlong *)(param_1 + 0x1f0),
                  (*(longlong *)(param_1 + 0x1f0) - *(longlong *)(param_1 + 0x1e8)) / 0x18,plVar4);
    FUN_1400b23c0(plVar4);
    (**(code **)(*plVar4 + 0x448))(plVar4,1,0);
    FUN_1400fed54(plVar4);
    uVar12 = FUN_1401643b8(param_1,0,0x7002,0);
    plVar4 = (longlong *)FUN_1400c0ae0(uVar12,local_1b8,0x162);
    plVar6 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Da,&local_1c0,0x160);
    local_1d0 = (longlong *)0x0;
    if ((*(longlong **)(*plVar6 + -0x18) == (longlong *)0x0) ||
       (plVar7 = (longlong *)(**(code **)(**(longlong **)(*plVar6 + -0x18) + 0x20))(),
       plVar7 == (longlong *)0x0)) {
      plVar7 = (longlong *)FUN_140101490();
      plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
    }
    if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    lVar5 = (**(code **)(*plVar7 + 0x18))();
    local_1d0 = (longlong *)(lVar5 + 0x18);
    local_1d8 = 1;
    local_1f8 = 2;
    FUN_140008be0(&local_1d0,*plVar6,*(undefined4 *)(*plVar6 + -0x10),&DAT_1403484c8);
    plVar6 = local_1d0;
    local_1c8 = (longlong *)0x0;
    if (((longlong *)local_1d0[-3] == (longlong *)0x0) ||
       (plVar7 = (longlong *)(**(code **)(*(longlong *)local_1d0[-3] + 0x20))(),
       plVar7 == (longlong *)0x0)) {
      plVar7 = (longlong *)FUN_140101490();
      plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
    }
    if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80004005);
    }
    lVar5 = (**(code **)(*plVar7 + 0x18))();
    local_1c8 = (longlong *)(lVar5 + 0x18);
    local_1d8 = 3;
    local_1f8 = *(undefined4 *)(*plVar4 + -0x10);
    FUN_140008be0(&local_1c8,plVar6,(int)plVar6[-2]);
    plVar7 = local_1c8;
    FUN_140100198(local_1c8,0x80000030,0);
    LOCK();
    plVar4 = plVar7 + -1;
    lVar5 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar5 < 2) {
      (**(code **)(*(longlong *)plVar7[-3] + 8))();
    }
    LOCK();
    plVar4 = plVar6 + -1;
    lVar5 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar5 < 2) {
      (**(code **)(*(longlong *)plVar6[-3] + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_1c0 + -1);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(*(longlong *)local_1c0[-3] + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_1b8[0] + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_1b8[0] + -0x18) + 8))();
    }
    uVar9 = 0;
  }
  return uVar9;
}


=== FUN_1400d1150 1400d1150

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d1150(longlong param_1,longlong *param_2)

{
  int *piVar1;
  short *psVar2;
  char cVar3;
  int iVar4;
  ulonglong uVar5;
  longlong *plVar6;
  short *psVar7;
  short *psVar8;
  ushort *puVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  longlong *plVar12;
  undefined8 ****ppppuVar13;
  short *psVar14;
  ulonglong uVar15;
  longlong lVar16;
  undefined4 uVar17;
  undefined4 extraout_XMM0_Da;
  undefined1 auStack_228 [32];
  undefined1 local_208;
  undefined8 local_1f8;
  undefined8 uStack_1f0;
  undefined8 local_1e8;
  undefined8 local_1e0;
  longlong local_1d8;
  undefined1 local_1d0 [32];
  undefined1 local_1b0 [32];
  undefined8 ****local_190;
  undefined8 uStack_188;
  ulonglong local_180;
  ulonglong local_178;
  longlong local_170;
  longlong *plStack_168;
  longlong local_160;
  longlong lStack_158;
  undefined8 local_150;
  undefined8 ****local_148;
  undefined8 uStack_140;
  longlong local_138;
  ulonglong local_130;
  undefined8 ****local_128 [2];
  longlong local_118;
  ulonglong local_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 uStack_e0;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined8 uStack_c0;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_228;
  uStack_188 = 0;
  local_180 = 0;
  local_178 = 0xf;
  local_190 = (undefined8 ****)0x0;
  uVar5 = (**(code **)(*param_2 + 0x68))(param_2);
  if (local_180 < uVar5) {
    uVar15 = uVar5 - local_180;
    if (local_178 - local_180 < uVar15) {
      local_208 = 0;
      FUN_140003200(&local_190,uVar15);
    }
    else {
      ppppuVar13 = &local_190;
      if (0xf < local_178) {
        ppppuVar13 = local_190;
      }
      lVar16 = (longlong)ppppuVar13 + local_180;
      local_180 = uVar5;
      FUN_1402d2e00(lVar16,0,uVar15);
      *(undefined1 *)(lVar16 + uVar15) = 0;
    }
  }
  else {
    ppppuVar13 = &local_190;
    if (0xf < local_178) {
      ppppuVar13 = local_190;
    }
    local_180 = uVar5;
    *(undefined1 *)((longlong)ppppuVar13 + uVar5) = 0;
  }
  ppppuVar13 = &local_190;
  if (0xf < local_178) {
    ppppuVar13 = local_190;
  }
  (**(code **)(*param_2 + 0x70))(param_2,ppppuVar13,uVar5 & 0xffffffff);
  plVar6 = (longlong *)(**(code **)(*param_2 + 0x20))(param_2,&local_1d8);
  lVar16 = -1;
  do {
    lVar16 = lVar16 + 1;
  } while (*(short *)(*plVar6 + lVar16 * 2) != 0);
  local_148 = (undefined8 ****)0x0;
  uStack_140 = 0;
  local_138 = 0;
  local_130 = 0;
  FUN_140003b50(&local_148);
  LOCK();
  piVar1 = (int *)(local_1d8 + -8);
  iVar4 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar4 < 2) {
    (**(code **)(**(longlong **)(local_1d8 + -0x18) + 8))();
  }
  ppppuVar13 = &local_148;
  if (7 < local_130) {
    ppppuVar13 = local_148;
  }
  psVar14 = (short *)((longlong)ppppuVar13 + local_138 * 2);
  psVar8 = psVar14;
  psVar7 = (short *)FUN_14000cac0();
  if (psVar7 != psVar8) {
    do {
      psVar2 = psVar14;
      if ((*psVar7 != 0x5c) && (*psVar7 != 0x2f)) break;
      psVar7 = psVar7 + 1;
    } while (psVar7 != psVar8);
    do {
      psVar14 = psVar2;
      if (psVar7 == psVar8) break;
      psVar8 = psVar14 + -1;
      if ((*psVar8 == 0x5c) || (psVar2 = psVar8, *psVar8 == 0x2f)) break;
    } while( true );
  }
  psVar8 = (short *)thunk_FUN_1400f0db0(psVar14);
  if ((psVar14 == psVar8) || (psVar7 = psVar8 + -1, psVar14 == psVar7)) {
LAB_1400d134f:
    psVar7 = psVar8;
  }
  else {
    if (*psVar7 != 0x2e) {
      for (psVar7 = psVar8 + -2; psVar14 != psVar7; psVar7 = psVar7 + -1) {
        if (*psVar7 == 0x2e) goto LAB_1400d1352;
      }
      goto LAB_1400d134f;
    }
    if ((psVar14 == psVar8 + -2) && (psVar8[-2] == 0x2e)) goto LAB_1400d134f;
  }
LAB_1400d1352:
  local_1f8 = 0;
  uStack_1f0 = 0;
  local_1e8 = 0;
  local_1e0 = 0;
  FUN_140003b50(&local_1f8,psVar7,(longlong)psVar8 - (longlong)psVar7 >> 1);
  FUN_1400034a0(local_1d0,&local_1f8);
  FUN_140034270(local_128,local_1d0);
  FUN_140002a40(local_1d0);
  FUN_140002a40(&local_1f8);
  ppppuVar13 = local_128;
  if (7 < local_110) {
    ppppuVar13 = local_128[0];
  }
  if (local_118 == 4) {
    puVar9 = &DAT_14034adc0;
    lVar16 = 4;
    do {
      if (*(ushort *)((longlong)(ppppuVar13 + -0x280695b8) + (longlong)puVar9) != *puVar9) {
        iVar4 = 1;
        if (*(ushort *)((longlong)(ppppuVar13 + -0x280695b8) + (longlong)puVar9) < *puVar9) {
          iVar4 = -1;
        }
        goto LAB_1400d13fc;
      }
      puVar9 = puVar9 + 1;
      lVar16 = lVar16 + -1;
    } while (lVar16 != 0);
    iVar4 = 0;
LAB_1400d13fc:
    if (iVar4 == 0) {
      local_108 = 0;
      uStack_100 = 0;
      local_f8 = 0;
      uStack_f0 = 0;
      local_e8 = 0;
      uStack_e0 = 0;
      local_d8 = 0;
      uStack_d0 = 0;
      local_c8 = 0;
      uStack_c0 = 0;
      local_b8 = 0;
      uStack_b0 = 0;
      local_a8 = 0;
      uStack_a0 = 0;
      local_98 = 0;
      uStack_90 = 0;
      local_88 = 0;
      uStack_80 = 0;
      local_78 = 0;
      uVar10 = FUN_140002ef0(local_1d0,&local_190);
      uVar10 = FUN_1400037b0(local_1b0,uVar10);
      FUN_140069be0(&local_108,uVar10);
      FUN_1400d3670(param_1);
      if (*(longlong *)(param_1 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_1f8 = *(undefined8 *)(param_1 + 0x180);
      uStack_1f0 = *(undefined8 *)(param_1 + 0x188);
      cVar3 = FUN_140069cf0(&local_108,&local_1f8,0);
      if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
        FUN_14012d570(5,0);
      }
      FUN_140030c30(&local_108);
      goto LAB_1400d15b7;
    }
  }
  ppppuVar13 = local_128;
  if (7 < local_110) {
    ppppuVar13 = local_128[0];
  }
  if (local_118 == 4) {
    puVar9 = &DAT_14034add0;
    lVar16 = 4;
    do {
      if (*(ushort *)((longlong)(ppppuVar13 + -0x280695ba) + (longlong)puVar9) != *puVar9) {
        iVar4 = 1;
        if (*(ushort *)((longlong)(ppppuVar13 + -0x280695ba) + (longlong)puVar9) < *puVar9) {
          iVar4 = -1;
        }
        goto LAB_1400d151b;
      }
      puVar9 = puVar9 + 1;
      lVar16 = lVar16 + -1;
    } while (lVar16 != 0);
    iVar4 = 0;
LAB_1400d151b:
    if (iVar4 == 0) {
      FUN_1402d2e00(&local_108,0,0xd0);
      uVar10 = FUN_140002ef0(local_1b0,&local_190);
      uVar10 = FUN_1400037b0(local_1d0,uVar10);
      FUN_14007d4d0(&local_108,uVar10);
      FUN_1400d3670(param_1);
      if (*(longlong *)(param_1 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_1f8 = *(undefined8 *)(param_1 + 0x180);
      uStack_1f0 = *(undefined8 *)(param_1 + 0x188);
      cVar3 = FUN_14007d5e0(&local_108,&local_1f8,0);
      if (cVar3 == '\0') {
                    /* WARNING: Subroutine does not return */
        FUN_14012d570(5,0);
      }
      FUN_140030d00(&local_108);
LAB_1400d15b7:
      uVar17 = 0;
      if (*(longlong *)(param_1 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_170 = *(longlong *)(param_1 + 0x180);
      plVar6 = *(longlong **)(param_1 + 0x188);
      plStack_168 = plVar6;
      if (plVar6 == (longlong *)0x0) {
        local_160 = 0;
        lStack_158 = 0;
        local_150 = 0;
      }
      else {
        LOCK();
        *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
        UNLOCK();
        local_160 = 0;
        lStack_158 = 0;
        local_150 = 0;
        LOCK();
        plVar12 = plVar6 + 1;
        lVar16 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar16 == 1) {
          uVar17 = (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            uVar17 = (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      if (*(int *)(local_170 + 8) < 1) {
        cVar3 = FUN_140063ba0(&local_170);
        uVar17 = extraout_XMM0_Da;
        if (cVar3 != '\0') {
          uVar17 = FUN_140064720(&local_170);
        }
      }
      if (local_160 != lStack_158) {
        puVar11 = (undefined8 *)FUN_1400c0ae0(uVar17,&local_1d8,0x241);
        FUN_140100198(*puVar11,0x40,0);
        LOCK();
        piVar1 = (int *)(local_1d8 + -8);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 < 2) {
          (**(code **)(**(longlong **)(local_1d8 + -0x18) + 8))();
        }
        plVar6 = (longlong *)(param_1 + 0x1e8);
        if (*plVar6 != *(longlong *)(param_1 + 0x1f0)) {
          FUN_1400648d0();
          *(longlong *)(param_1 + 0x1f0) = *plVar6;
        }
        if (plVar6 != &local_160) {
          FUN_1400d3bb0(plVar6,local_160,(lStack_158 - local_160) / 0x18);
        }
        plVar12 = (longlong *)FUN_14010423c();
        if (plVar12 == (longlong *)0x0) {
          lVar16 = 0;
        }
        else {
          lVar16 = (**(code **)(*plVar12 + 0xe8))(plVar12);
        }
        plVar12 = (longlong *)(lVar16 + 0x6d90);
        *(longlong *)(lVar16 + 0x7270) = param_1;
        FUN_1400b3a40(*plVar6,*(longlong *)(param_1 + 0x1f0),
                      (*(longlong *)(param_1 + 0x1f0) - *plVar6) / 0x18,plVar12);
        FUN_1400b23c0(plVar12);
        (**(code **)(*plVar12 + 0x448))(plVar12,1,0);
        FUN_1400fed54(plVar12);
        FUN_1401643b8(param_1,0,0x7002,0);
      }
      FUN_140048f50(*(longlong *)(param_1 + 0x180),*(longlong *)(param_1 + 0x180) + 0x328);
      FUN_1401643b8(param_1,0,0x7002,0);
      plVar6 = (longlong *)FUN_14010423c();
      if (plVar6 == (longlong *)0x0) {
        uVar10 = 0;
      }
      else {
        uVar10 = (**(code **)(*plVar6 + 0xe8))(plVar6);
      }
      uVar10 = FUN_1400e9a50(uVar10);
      local_1f8 = 0;
      uStack_1f0 = 0;
      local_1e8 = 0;
      local_1e0 = 0;
      FUN_140003b50(&local_1f8,&DAT_14034796c,0);
      FUN_140043840(uVar10,&local_1f8);
      FUN_140002a40(&local_1f8);
      FUN_140064840(&local_160);
      plVar6 = plStack_168;
      if (plStack_168 != (longlong *)0x0) {
        LOCK();
        plVar12 = plStack_168 + 1;
        lVar16 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar16 == 1) {
          (**(code **)*plStack_168)(plStack_168);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      FUN_140002a40(local_128);
      FUN_140002a40(&local_148);
      FUN_140003430(&local_190);
      return 1;
    }
  }
                    /* WARNING: Subroutine does not return */
  FUN_14012d570(5,0);
}


=== FUN_1400d1ad0 1400d1ad0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

bool FUN_1400d1ad0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  ulonglong uVar7;
  int iVar8;
  undefined8 *puVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  bool bVar12;
  undefined1 auStack_738 [32];
  undefined ***local_718;
  longlong *plStack_710;
  undefined ***local_708;
  longlong local_700;
  undefined8 *puStack_6f8;
  undefined8 *local_6f0;
  undefined8 *local_6e8;
  undefined8 *puStack_6e0;
  undefined8 *local_6d8;
  undefined **local_6d0;
  longlong local_6c8;
  longlong *local_6c0;
  undefined **local_6b8 [46];
  undefined1 local_548;
  undefined8 local_540;
  undefined8 local_538;
  undefined8 uStack_530;
  undefined1 local_528;
  undefined8 local_520;
  undefined8 local_518;
  undefined **local_510 [29];
  undefined **local_428 [29];
  undefined8 local_340;
  undefined **local_338 [29];
  undefined **local_250 [29];
  undefined8 local_168;
  undefined **local_160 [29];
  undefined1 local_78;
  longlong *local_70;
  longlong local_68;
  undefined8 uStack_60;
  undefined8 local_58;
  ulonglong local_50;
  undefined1 local_48;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_738;
  local_700 = 0;
  puStack_6f8 = (undefined8 *)0x0;
  local_6f0 = (undefined8 *)0x0;
  local_6e8 = (undefined8 *)0x0;
  puStack_6e0 = (undefined8 *)0x0;
  local_6d8 = (undefined8 *)0x0;
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterNoteWidth1Gen>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidth1Gen::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidth1Gen::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterNoteWidthAir>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidthAir::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidthAir::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterNoteWidthStar>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidthStar::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidthStar::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterNoteWidthAmazonPlus>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidthAmazonPlus::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNoteWidthAmazonPlus::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plStack_710 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterOverlappedTap>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plStack_710 = *(longlong **)(param_1 + 0x188);
    FUN_140065b00(plVar3 + 2,&local_718);
    plStack_710 = plVar3;
  }
  local_718 = (undefined ***)(plStack_710 + 2);
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plStack_710;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterStraightSlide>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterStraightSlide::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterStraightSlide::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterIkasuSlide>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterIkasuSlide::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterIkasuSlide::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)
              std::_Ref_count_obj2<ChuniChartProofreadFilterAirSlideCrushNoActHold>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterAirSlideCrushNoActHold::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterAirSlideCrushNoActHold::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterAwesomeExTap>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterAwesomeExTap::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterAwesomeExTap::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterNewerAwesomeExTap>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNewerAwesomeExTap::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterNewerAwesomeExTap::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterAirDown>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterAirDown::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterAirDown::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterInvertedAir>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterInvertedAir::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterInvertedAir::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterLongEndNoAir>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterLongEndNoAir::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterLongEndNoAir::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plVar3 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterDefectiveExLong>::vftable;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar10 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar10;
    if (plVar10 == (longlong *)0x0) {
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterDefectiveExLong::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
      FUN_140064d90(plVar3 + 2,&local_718);
      plVar3[2] = (longlong)ChuniChartProofreadFilterDefectiveExLong::vftable;
      LOCK();
      plVar2 = plVar10 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  local_718 = (undefined ***)(plVar3 + 2);
  plStack_710 = plVar3;
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plVar3;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = (longlong *)FUN_1400f3188(0x28);
  local_708 = (undefined ***)plVar3;
  if (plVar3 == (longlong *)0x0) {
    plStack_710 = (longlong *)0x0;
  }
  else {
    *plVar3 = 0;
    plVar3[1] = 0;
    *(undefined4 *)(plVar3 + 1) = 1;
    *(undefined4 *)((longlong)plVar3 + 0xc) = 1;
    *plVar3 = (longlong)std::_Ref_count_obj2<ChuniChartProofreadFilterOutOfFieldUnplayable>::vftable
    ;
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plStack_710 = *(longlong **)(param_1 + 0x188);
    FUN_140067720(plVar3 + 2,&local_718);
    plStack_710 = plVar3;
  }
  local_718 = (undefined ***)(plStack_710 + 2);
  if (puStack_6f8 == local_6f0) {
    FUN_1400d4540(&local_700,puStack_6f8,&local_718);
    plVar3 = plStack_710;
  }
  else {
    *puStack_6f8 = local_718;
    puStack_6f8[1] = plStack_710;
    puStack_6f8 = puStack_6f8 + 2;
    plVar3 = (longlong *)0x0;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar3 + 1;
    lVar5 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  FUN_1402d2e00(local_6b8,0,0x678);
  plVar3 = (longlong *)FUN_14010423c();
  if (plVar3 == (longlong *)0x0) {
    uVar4 = 0;
  }
  else {
    uVar4 = (**(code **)(*plVar3 + 0xe8))(plVar3);
  }
  FUN_140102524(local_6b8,0x150,uVar4);
  local_548 = 1;
  local_540 = 0;
  local_538 = 0;
  uStack_530 = 0;
  local_528 = 1;
  local_520 = 0;
  local_518 = 0;
  local_6b8[0] = CDialogProofread::vftable;
  local_708 = local_510;
  CWnd::CWnd((CWnd *)local_510);
  local_510[0] = CDarkListCtrl::vftable;
  CWnd::CWnd((CWnd *)local_428);
  local_428[0] = CDarkHeaderCtrl::vftable;
  local_340 = 0xffffffffffffffff;
  local_718 = local_338;
  CWnd::CWnd((CWnd *)local_338);
  local_338[0] = CDarkListCtrl::vftable;
  CWnd::CWnd((CWnd *)local_250);
  local_250[0] = CDarkHeaderCtrl::vftable;
  local_168 = 0xffffffffffffffff;
  CWnd::CWnd((CWnd *)local_160);
  local_160[0] = CDarkComboBox::vftable;
  local_78 = 0;
  local_70 = &local_700;
  local_68 = 0;
  uStack_60 = 0;
  local_58 = 0;
  local_50 = 0;
  local_48 = 0;
  FUN_1400411d0(&local_68,(longlong)puStack_6f8 - local_700 >> 4);
  lVar5 = FUN_1400ff748(local_6b8);
  puVar9 = puStack_6e0;
  if (lVar5 == 1) {
    puVar11 = local_6e8;
    if (local_6e8 != puStack_6e0) {
      do {
        plVar3 = (longlong *)puVar11[1];
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar10 = plVar3 + 1;
          lVar5 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        puVar11 = puVar11 + 2;
      } while (puVar11 != puVar9);
      puStack_6e0 = local_6e8;
    }
    iVar8 = 0;
    puVar9 = puStack_6e0;
    if (local_50 != 0) {
      uVar7 = 0;
      lVar5 = 0;
      do {
        if ((*(uint *)(local_68 + (uVar7 >> 5) * 4) >> ((byte)uVar7 & 0x1f) & 1) != 0) {
          puVar11 = (undefined8 *)(*local_70 + lVar5);
          if (puVar9 == local_6d8) {
            FUN_140020c00(&local_6e8,puVar9);
            puVar9 = puStack_6e0;
          }
          else {
            *puVar9 = 0;
            puVar9[1] = 0;
            if (puVar11[1] != 0) {
              LOCK();
              piVar1 = (int *)(puVar11[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            *puVar9 = *puVar11;
            puVar9[1] = puVar11[1];
            puStack_6e0 = puStack_6e0 + 2;
            puVar9 = puStack_6e0;
          }
        }
        iVar8 = iVar8 + 1;
        lVar5 = lVar5 + 0x10;
        uVar7 = (ulonglong)iVar8;
      } while (uVar7 < local_50);
    }
    puVar11 = local_6e8;
    if (*(longlong *)(param_1 + 0x1e8) != *(longlong *)(param_1 + 0x1f0)) {
      FUN_1400648d0();
      *(undefined8 *)(param_1 + 0x1f0) = *(undefined8 *)(param_1 + 0x1e8);
      puVar11 = local_6e8;
      puVar9 = puStack_6e0;
    }
    for (; puVar11 != puVar9; puVar11 = puVar11 + 2) {
      (**(code **)(*(longlong *)*puVar11 + 0x18))((longlong *)*puVar11,param_1 + 0x1e8);
    }
    if (*(longlong *)(param_1 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_718 = *(undefined ****)(param_1 + 0x180);
    plVar3 = *(longlong **)(param_1 + 0x188);
    plStack_710 = plVar3;
    if (plVar3 == (longlong *)0x0) {
      FUN_140064d90(&local_6d0,&local_718);
      local_6d0 = ChuniChartProofreadFilterInvalidLong::vftable;
    }
    else {
      LOCK();
      *(int *)(plVar3 + 1) = (int)plVar3[1] + 1;
      UNLOCK();
      FUN_140064d90(&local_6d0,&local_718);
      local_6d0 = ChuniChartProofreadFilterInvalidLong::vftable;
      LOCK();
      plVar10 = plVar3 + 1;
      lVar5 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    plVar3 = *(longlong **)(local_6c8 + 0x330);
    for (plVar10 = *(longlong **)(local_6c8 + 0x328); plVar10 != plVar3; plVar10 = plVar10 + 2) {
      FUN_140067370(&local_6d0,*plVar10 + 0x58,param_1 + 0x1e8,*(undefined4 *)(*plVar10 + 0x4c));
    }
    if (local_6c0 != (longlong *)0x0) {
      LOCK();
      plVar3 = local_6c0 + 1;
      lVar5 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_6c0)(local_6c0);
        LOCK();
        piVar1 = (int *)((longlong)local_6c0 + 0xc);
        iVar8 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*local_6c0 + 8))(local_6c0);
        }
      }
    }
    plVar3 = (longlong *)FUN_14010423c();
    if (plVar3 == (longlong *)0x0) {
      lVar5 = 0;
    }
    else {
      lVar5 = (**(code **)(*plVar3 + 0xe8))(plVar3);
    }
    plVar3 = (longlong *)(lVar5 + 0x6d90);
    *(longlong *)(lVar5 + 0x7270) = param_1;
    FUN_1400b3a40(*(longlong *)(param_1 + 0x1e8),*(longlong *)(param_1 + 0x1f0),
                  (*(longlong *)(param_1 + 0x1f0) - *(longlong *)(param_1 + 0x1e8)) / 0x18,plVar3);
    FUN_1400b23c0(plVar3);
    (**(code **)(*plVar3 + 0x448))(plVar3,1,0);
    FUN_1400fed54(plVar3);
    FUN_1401643b8(param_1,0,0x7002,0);
    lVar6 = *(longlong *)(param_1 + 0x1f0) - *(longlong *)(param_1 + 0x1e8);
    lVar5 = lVar6 >> 0x3f;
    bVar12 = lVar6 / 0x18 + lVar5 == lVar5;
  }
  else {
    bVar12 = true;
  }
  FUN_14003fbb0(local_6b8);
  if (local_6e8 != (undefined8 *)0x0) {
    FUN_140020260(local_6e8,puStack_6e0);
    uVar7 = (longlong)local_6d8 - (longlong)local_6e8 & 0xfffffffffffffff0;
    if (0xfff < uVar7) {
      if (0x1f < (ulonglong)((longlong)local_6e8 + (-8 - local_6e8[-1]))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(local_6e8[-1],uVar7 + 0x27);
      }
    }
    FUN_140004c40();
    local_6e8 = (undefined8 *)0x0;
    puStack_6e0 = (undefined8 *)0x0;
    local_6d8 = (undefined8 *)0x0;
  }
  if (local_700 != 0) {
    FUN_140020260(local_700,puStack_6f8);
    uVar7 = (longlong)local_6f0 - local_700 & 0xfffffffffffffff0;
    if (0xfff < uVar7) {
      if (0x1f < (local_700 - *(longlong *)(local_700 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_700 + -8),uVar7 + 0x27);
      }
    }
    FUN_140004c40();
  }
  return bVar12;
}


=== FUN_1400c3490 1400c3490

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400c3490(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  longlong lVar6;
  
  *param_1 = CMargreteDoc::vftable;
  if (param_1 == DAT_140406850) {
    if (DAT_1404067e9 != '\0') {
      if (DAT_1404067e0 != 0) {
        BASS_ChannelStop();
      }
      timeKillEvent(DAT_140406878);
      DAT_140406878 = 0;
      DAT_1404067e9 = '\0';
    }
    _DAT_140406868 = 0;
    puVar4 = &DAT_140406858;
    if (7 < DAT_140406870) {
      puVar4 = DAT_140406858;
    }
    *(undefined2 *)puVar4 = 0;
    DAT_140406850 = (undefined8 *)0x0;
  }
  plVar5 = (longlong *)FUN_14010423c();
  if (plVar5 != (longlong *)0x0) {
    lVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    if (lVar6 != 0) {
      plVar5 = (longlong *)(lVar6 + 0x6d90);
      if (*(undefined8 **)(lVar6 + 0x7270) == param_1) {
        iVar3 = (**(code **)(*plVar5 + 0x3b8))(plVar5);
        if (iVar3 == 0) {
          (**(code **)(*plVar5 + 0x448))(plVar5,0,0,0);
        }
        *(undefined8 *)(lVar6 + 0x7270) = 0;
        FUN_1400b23c0(plVar5);
      }
      (**(code **)(*(longlong *)(lVar6 + 0x7d20) + 0x740))((longlong *)(lVar6 + 0x7d20),0);
    }
  }
  FUN_1400c3410(param_1 + 0x45);
  FUN_14006ed30(param_1 + 0x43,param_1 + 0x43,*(undefined8 *)(param_1[0x43] + 8));
  FUN_140004c40(param_1[0x43],0x38);
  FUN_1400200e0(param_1 + 0x40);
  FUN_140064840(param_1 + 0x3d);
  FUN_1400c33b0(param_1 + 0x38);
  FUN_140002a40(param_1 + 0x33);
  lVar6 = param_1[0x32];
  if (lVar6 != 0) {
    FUN_1400d3a20(lVar6 + 0x40);
    FUN_1400200e0(lVar6 + 0x28);
    FUN_140004c40(lVar6,0x58);
  }
  plVar5 = (longlong *)param_1[0x31];
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar5 + 1;
    lVar6 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  FUN_1401615f4(param_1);
  return;
}


