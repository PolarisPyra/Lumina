=== FUN_140043840 140043840

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140043840(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  char cVar5;
  longlong lVar6;
  longlong *plVar7;
  ulonglong uVar8;
  longlong lVar9;
  undefined1 auStack_1d8 [32];
  longlong *local_1b8;
  longlong *local_1b0;
  undefined8 local_1a8;
  undefined8 uStack_1a0;
  undefined8 local_198;
  undefined8 local_190;
  undefined8 local_188;
  undefined8 uStack_180;
  undefined **local_170;
  undefined8 uStack_168;
  longlong *local_160;
  undefined8 uStack_158;
  undefined8 local_150;
  longlong *local_148;
  longlong *plStack_140;
  undefined1 local_138 [48];
  longlong *local_108;
  longlong *local_100;
  longlong *local_e8;
  ulonglong *local_e0;
  int *local_d0;
  ulonglong local_b8;
  ulonglong local_b0;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_1d8;
  local_1b8 = (longlong *)((ulonglong)local_1b8 & 0xffffffff00000000);
  if ((*(char *)(param_1 + 0x12d0) != '\0') && (*(char *)(param_1 + 0x12d1) == '\0')) {
    FUN_1402d2e00(local_138,0,0xf8);
    FUN_140046310(local_138);
    lVar6 = *(longlong *)(param_1 + 0x1a8);
    if (*(longlong *)(lVar6 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar6 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    uStack_168 = *(undefined8 *)(lVar6 + 0x180);
    plVar7 = *(longlong **)(lVar6 + 0x188);
    local_170 = ChuniChartUgcExporter::vftable;
    local_160 = plVar7;
    if (plVar7 == (longlong *)0x0) {
      uStack_158 = 0;
      local_150 = 0;
    }
    else {
      LOCK();
      *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
      UNLOCK();
      uStack_158 = 0;
      local_150 = 0;
      LOCK();
      plVar2 = plVar7 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    cVar5 = FUN_14007a180(&local_170,local_138);
    if (cVar5 != '\0') {
      *(undefined1 *)(param_1 + 0x12f0) = 0;
      local_1b8 = (longlong *)FUN_1400f3188(0x60);
      if (local_1b8 == (longlong *)0x0) {
        plVar7 = (longlong *)0x0;
      }
      else {
        *local_1b8 = 0;
        local_1b8[1] = 0;
        *(undefined4 *)(local_1b8 + 1) = 1;
        *(undefined4 *)((longlong)local_1b8 + 0xc) = 1;
        *local_1b8 = (longlong)std::_Ref_count_obj2<UmiguriSyncMessage::BodyLoadChart2>::vftable;
        local_1b8[2] = 0;
        local_1b8[3] = 0;
        local_1b8[4] = 0;
        local_1b8[5] = 0;
        local_1b8[6] = 0;
        local_1b8[7] = 0;
        local_1b8[8] = 0;
        local_1b8[9] = 0;
        local_1b8[10] = 0;
        local_1b8[0xb] = 0;
        local_1b8[3] = 0;
        local_1b8[4] = 0;
        local_1b8[5] = 0;
        local_1b8[6] = 7;
        *(undefined2 *)(local_1b8 + 3) = 0;
        local_1b8[7] = 0;
        local_1b8[8] = 0;
        local_1b8[9] = 0;
        local_1b8[10] = 7;
        *(undefined2 *)(local_1b8 + 7) = 0;
        local_1b8[2] = (longlong)UmiguriSyncMessage::BodyLoadChart2::vftable;
        plVar7 = local_1b8;
      }
      plVar2 = plVar7 + 2;
      local_148 = plVar2;
      plStack_140 = plVar7;
      if (plVar7 + 3 != param_2) {
        plVar3 = param_2 + 2;
        if (7 < (ulonglong)param_2[3]) {
          param_2 = (longlong *)*param_2;
        }
        FUN_14000cf80(plVar7 + 3,param_2,*plVar3);
      }
      uStack_1a0 = 0;
      local_198 = 0;
      local_190 = 7;
      local_1a8 = 0;
      local_1b8 = (longlong *)CONCAT44(local_1b8._4_4_,5);
      local_188 = 0;
      uStack_180 = 0;
      if ((((byte)local_b0 & 0x22) == 2) || (uVar8 = *local_e0, uVar8 == 0)) {
        if (((local_b0 & 4) == 0) && (*local_e8 != 0)) {
          lVar6 = *local_108;
          lVar9 = ((longlong)*local_d0 * 2 - lVar6) + *local_e8 >> 1;
        }
        else {
          lVar9 = 0;
          lVar6 = 0;
        }
      }
      else {
        lVar6 = *local_100;
        if (uVar8 < local_b8) {
          uVar8 = local_b8;
        }
        lVar9 = (longlong)(uVar8 - lVar6) >> 1;
      }
      if (lVar6 != 0) {
        FUN_14000cf80(&local_1a8,lVar6,lVar9);
      }
      FUN_140003010(plVar7 + 7,&local_1a8);
      FUN_140002a40(&local_1a8);
      *(undefined4 *)(plVar7 + 0xb) = 0x7d1;
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      local_1b8 = plVar2;
      local_1b0 = plVar7;
      FUN_1400bb050(param_1 + 0x12a0,&local_1b8);
      plVar2 = local_1b0;
      if (local_1b0 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_1b0 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_1b0)(local_1b0);
          LOCK();
          piVar1 = (int *)((longlong)plVar2 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar2 + 8))(plVar2);
          }
        }
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar7 + 1;
        lVar6 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
    }
    plVar7 = local_160;
    if (local_160 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_160 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*local_160)(local_160);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    FUN_140043bf0(local_138);
  }
  return;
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


