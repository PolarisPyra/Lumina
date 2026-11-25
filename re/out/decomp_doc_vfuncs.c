=== FUN_1400c3bb0 1400c3bb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400c3bb0(longlong *param_1,longlong param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  char cVar5;
  longlong lVar6;
  ulonglong uVar7;
  longlong *plVar8;
  undefined8 *******pppppppuVar9;
  ulonglong uVar10;
  longlong lVar11;
  undefined1 auStack_208 [32];
  undefined1 local_1e8;
  ulonglong local_1d8;
  longlong lStack_1d0;
  undefined8 *******local_1c8;
  undefined8 uStack_1c0;
  ulonglong local_1b8;
  ulonglong local_1b0;
  longlong local_1a8;
  longlong *plStack_1a0;
  longlong local_198;
  longlong lStack_190;
  undefined8 local_188;
  undefined8 *******local_180;
  undefined1 *puStack_178;
  ulonglong local_170;
  longlong *plStack_168;
  undefined8 local_160;
  undefined8 uStack_158;
  undefined **local_150;
  longlong local_148;
  longlong *plStack_140;
  undefined1 local_138 [16];
  undefined1 local_128 [32];
  longlong *local_108;
  longlong *local_100;
  longlong *local_e8;
  ulonglong *local_e0;
  int *local_d0;
  ulonglong local_b8;
  ulonglong local_b0;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_208;
  local_1d8 = local_1d8 & 0xffffffff00000000;
  if ((~*(uint *)(param_2 + 0x20) & 1) == 0) {
    FUN_1402d2e00(local_138,0,0xf8);
    FUN_140031820(local_138);
    plVar8 = *(longlong **)(param_2 + 0x30);
    uStack_1c0 = 0;
    local_1b8 = 0;
    local_1b0 = 0xf;
    local_1c8 = (undefined8 *******)0x0;
    uVar7 = (**(code **)(*plVar8 + 0x68))(plVar8);
    if (local_1b8 < uVar7) {
      uVar10 = uVar7 - local_1b8;
      if (local_1b0 - local_1b8 < uVar10) {
        local_1e8 = 0;
        FUN_140003200(&local_1c8,uVar10);
      }
      else {
        pppppppuVar9 = &local_1c8;
        if (0xf < local_1b0) {
          pppppppuVar9 = local_1c8;
        }
        lVar6 = (longlong)pppppppuVar9 + local_1b8;
        local_1b8 = uVar7;
        FUN_1402d2e00(lVar6,0,uVar10);
        *(undefined1 *)(uVar10 + lVar6) = 0;
      }
    }
    else {
      pppppppuVar9 = &local_1c8;
      if (0xf < local_1b0) {
        pppppppuVar9 = local_1c8;
      }
      local_1b8 = uVar7;
      *(undefined1 *)((longlong)pppppppuVar9 + uVar7) = 0;
    }
    pppppppuVar9 = &local_1c8;
    if (0xf < local_1b0) {
      pppppppuVar9 = local_1c8;
    }
    (**(code **)(*plVar8 + 0x70))(plVar8,pppppppuVar9,uVar7 & 0xffffffff);
    pppppppuVar9 = &local_1c8;
    if (0xf < local_1b0) {
      pppppppuVar9 = local_1c8;
    }
    FUN_14005c240(local_128,pppppppuVar9,local_1b8);
    FUN_140003430(&local_1c8);
    uStack_158 = 0;
    local_180 = (undefined8 *******)ChuniChartMgxcParserV2::vftable;
    puStack_178 = local_138;
    local_170 = 0;
    plStack_168 = (longlong *)0x0;
    local_160 = DAT_140398678;
    if (param_1[0x31] != 0) {
      LOCK();
      piVar1 = (int *)(param_1[0x31] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1d8 = param_1[0x30];
    lStack_1d0 = param_1[0x31];
    cVar5 = FUN_140060b10(&local_180,&local_1d8,0);
    if (cVar5 == '\0') {
                    /* WARNING: Subroutine does not return */
      FUN_14012d570(5,0);
    }
    if (param_1[0x31] != 0) {
      LOCK();
      piVar1 = (int *)(param_1[0x31] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1a8 = param_1[0x30];
    plVar8 = (longlong *)param_1[0x31];
    plStack_1a0 = plVar8;
    if (plVar8 == (longlong *)0x0) {
      local_198 = 0;
      lStack_190 = 0;
      local_188 = 0;
    }
    else {
      LOCK();
      *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
      UNLOCK();
      local_198 = 0;
      lStack_190 = 0;
      local_188 = 0;
      LOCK();
      plVar4 = plVar8 + 1;
      lVar6 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    if ((*(int *)(local_1a8 + 8) < 1) && (cVar5 = FUN_140063ba0(&local_1a8), cVar5 != '\0')) {
      FUN_140064720(&local_1a8);
    }
    if (local_198 != lStack_190) {
      FUN_140100198(&DAT_1403933b8,0x40,0);
      plVar8 = param_1 + 0x3d;
      if (*plVar8 != param_1[0x3e]) {
        FUN_1400648d0();
        param_1[0x3e] = *plVar8;
      }
      if (plVar8 != &local_198) {
        FUN_1400d3bb0(plVar8,local_198,(lStack_190 - local_198) / 0x18);
      }
      plVar8 = (longlong *)FUN_14010423c();
      if ((plVar8 != (longlong *)0x0) && (lVar6 = (**(code **)(*plVar8 + 0xe8))(plVar8), lVar6 != 0)
         ) {
        plVar8 = (longlong *)(lVar6 + 0x6d90);
        *(longlong **)(lVar6 + 0x7270) = param_1;
        FUN_1400b3a40(param_1[0x3d],param_1[0x3e],(param_1[0x3e] - param_1[0x3d]) / 0x18,plVar8);
        FUN_1400b23c0(plVar8);
        (**(code **)(*plVar8 + 0x448))(plVar8,1,0);
        FUN_1400fed54(plVar8);
      }
      FUN_1401643b8(param_1,0,0x7002,0);
    }
    FUN_140048f50(param_1[0x30],param_1[0x30] + 0x328);
    FUN_140064840(&local_198);
    plVar8 = plStack_1a0;
    if (plStack_1a0 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_1a0 + 1;
      lVar6 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_1a0)(plStack_1a0);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    plVar8 = plStack_168;
    if (plStack_168 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_168 + 1;
      lVar6 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_168)(plStack_168);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
  }
  else {
    plVar8 = *(longlong **)(param_2 + 0x30);
    FUN_1402d2e00(local_138,0,0xf8);
    FUN_140031820(local_138);
    if (param_1[0x31] != 0) {
      LOCK();
      piVar1 = (int *)(param_1[0x31] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_148 = param_1[0x30];
    plVar4 = (longlong *)param_1[0x31];
    local_150 = ChuniChartMgxcExporterV2::vftable;
    plStack_140 = plVar4;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
      UNLOCK();
      LOCK();
      plVar2 = plVar4 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    local_1d8 = (**(code **)(*param_1 + 0xd0))(param_1);
    do {
      if (local_1d8 == 0) goto LAB_1400c3d2e;
      lVar6 = (**(code **)(*param_1 + 0xd8))(param_1,&local_1d8);
    } while (lVar6 == 0);
    if (*(longlong *)(lVar6 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar6 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar4 = *(longlong **)(lVar6 + 0x100);
    *(undefined4 *)(param_1[0x30] + 0x410) = *(undefined4 *)(*(longlong *)(lVar6 + 0xf8) + 0x28);
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar4 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
LAB_1400c3d2e:
    cVar5 = FUN_14005a2c0(&local_150,local_138);
    if (cVar5 == '\0') {
                    /* WARNING: Subroutine does not return */
      FUN_14012d570(0,0);
    }
    puStack_178 = (undefined1 *)0x0;
    local_170 = 0;
    plStack_168 = (longlong *)0xf;
    local_180 = (undefined8 *******)0x0;
    local_1d8 = CONCAT44(local_1d8._4_4_,2);
    local_1c8 = (undefined8 *******)0x0;
    uStack_1c0 = 0;
    local_1b8 = 0;
    if ((((byte)local_b0 & 0x22) == 2) || (uVar7 = *local_e0, uVar7 == 0)) {
      if (((local_b0 & 4) == 0) && (*local_e8 != 0)) {
        lVar6 = *local_108;
        lVar11 = (*local_d0 - lVar6) + *local_e8;
      }
      else {
        lVar11 = 0;
        lVar6 = 0;
      }
    }
    else {
      lVar6 = *local_100;
      if (uVar7 < local_b8) {
        uVar7 = local_b8;
      }
      lVar11 = uVar7 - lVar6;
    }
    if (lVar6 != 0) {
      FUN_140033ce0(&local_180,lVar6,lVar11);
    }
    pppppppuVar9 = &local_180;
    if ((longlong *)0xf < plStack_168) {
      pppppppuVar9 = local_180;
    }
    (**(code **)(*plVar8 + 0x78))(plVar8,pppppppuVar9,local_170 & 0xffffffff);
    FUN_140003430(&local_180);
    plVar8 = plStack_140;
    if (plStack_140 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_140 + 1;
      lVar6 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_140)(plStack_140);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
  }
  FUN_14002ff40(local_138);
  return;
}


=== FUN_1400d4a40 1400d4a40

longlong FUN_1400d4a40(longlong param_1)

{
  longlong *plVar1;
  undefined8 *puVar2;
  
  plVar1 = (longlong *)(param_1 + 0x118);
  if (*plVar1 == 0) {
    puVar2 = (undefined8 *)FUN_1400f3188();
    if (puVar2 == (undefined8 *)0x0) {
      puVar2 = (undefined8 *)0x0;
    }
    else {
      puVar2[1] = 0;
      puVar2[2] = 0;
      *puVar2 = ATL::IDocument::vftable;
      *(undefined4 *)(puVar2 + 1) = 0;
      *puVar2 = CDocument::CDocumentAdapter::vftable;
      puVar2[2] = param_1;
    }
    *plVar1 = (longlong)puVar2;
  }
  if ((longlong *)*plVar1 == (longlong *)0x0) {
    return 0;
  }
  (**(code **)(*(longlong *)*plVar1 + 8))();
  return *plVar1;
}


=== FUN_14009a1a0 14009a1a0

undefined4 FUN_14009a1a0(longlong param_1)

{
  return *(undefined4 *)(param_1 + 0x90);
}


=== FUN_1400c4850 1400c4850

void FUN_1400c4850(longlong param_1,undefined4 param_2)

{
  longlong *plVar1;
  longlong lVar2;
  
  *(undefined4 *)(param_1 + 0x90) = param_2;
  plVar1 = (longlong *)FUN_14010423c();
  if (plVar1 != (longlong *)0x0) {
    lVar2 = (**(code **)(*plVar1 + 0xe8))();
    if (lVar2 != 0) {
      plVar1 = (longlong *)FUN_14010423c();
      if (plVar1 == (longlong *)0x0) {
                    /* WARNING: Could not recover jumptable at 0x0001400c48b5. Too many branches */
                    /* WARNING: Treating indirect jump as call */
        (**(code **)(lRam0000000000000000 + 0x348))(0,1);
        return;
      }
      plVar1 = (longlong *)(**(code **)(*plVar1 + 0xe8))(plVar1);
                    /* WARNING: Could not recover jumptable at 0x0001400c48a0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(*plVar1 + 0x348))(plVar1,1);
      return;
    }
  }
  return;
}


=== FUN_1400d3670 1400d3670

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400d3670(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  undefined1 local_20 [8];
  longlong *local_18;
  
  if (param_1 == DAT_140406850) {
    if (DAT_1404067e9 != '\0') {
      if (DAT_1404067e0 != 0) {
        BASS_ChannelStop();
      }
      if (DAT_140406850 != 0) {
        FUN_14000b6b0(&DAT_1404067d8,2);
      }
      timeKillEvent(DAT_140406878);
      DAT_140406878 = 0;
      DAT_1404067e9 = '\0';
    }
    _DAT_140406868 = 0;
    puVar6 = &DAT_140406858;
    if (7 < DAT_140406870) {
      puVar6 = DAT_140406858;
    }
    *(undefined2 *)puVar6 = 0;
    DAT_140406850 = 0;
  }
  puVar6 = (undefined8 *)(param_1 + 0x198);
  *(undefined8 *)(param_1 + 0x1a8) = 0;
  if (7 < *(ulonglong *)(param_1 + 0x1b0)) {
    puVar6 = (undefined8 *)*puVar6;
  }
  *(undefined2 *)puVar6 = 0;
  lVar4 = *(longlong *)(param_1 + 0x218);
  *(undefined1 *)(param_1 + 0x1b8) = 1;
  FUN_14006ed30(param_1 + 0x218,param_1 + 0x218,*(undefined8 *)(lVar4 + 8));
  *(longlong *)(lVar4 + 8) = lVar4;
  *(longlong *)lVar4 = lVar4;
  *(longlong *)(lVar4 + 0x10) = lVar4;
  *(undefined8 *)(param_1 + 0x220) = 0;
  FUN_1400c30f0(param_1 + 0x228);
  plVar3 = (longlong *)FUN_14010423c();
  if (plVar3 != (longlong *)0x0) {
    lVar4 = (**(code **)(*plVar3 + 0xe8))(plVar3);
    if ((lVar4 != 0) &&
       (plVar3 = (longlong *)(lVar4 + 0x6d90), *(longlong *)(lVar4 + 0x7270) == param_1)) {
      iVar2 = (**(code **)(*plVar3 + 0x3b8))(plVar3);
      if (iVar2 == 0) {
        (**(code **)(*plVar3 + 0x448))(plVar3,0,0,0);
      }
      *(undefined8 *)(lVar4 + 0x7270) = 0;
      FUN_1400b23c0(plVar3);
    }
  }
  uVar5 = FUN_140034310(local_20);
  FUN_140004910(param_1 + 0x180,uVar5);
  if (local_18 != (longlong *)0x0) {
    LOCK();
    plVar3 = local_18 + 1;
    lVar4 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*local_18)(local_18);
      LOCK();
      piVar1 = (int *)((longlong)local_18 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*local_18 + 8))(local_18);
      }
    }
  }
  puVar6 = (undefined8 *)FUN_1400f3188(0x58);
  if (puVar6 == (undefined8 *)0x0) {
    puVar6 = (undefined8 *)0x0;
  }
  else {
    *puVar6 = 0;
    puVar6[1] = 0;
    puVar6[2] = 0;
    puVar6[3] = 0;
    puVar6[4] = 0;
    puVar6[5] = 0;
    puVar6[6] = 0;
    puVar6[7] = 0;
    puVar6[8] = 0;
    puVar6[9] = 0;
    puVar6[1] = 0x7ff;
    *(undefined4 *)(puVar6 + 4) = 1;
    puVar6[5] = 0;
    puVar6[6] = 0;
    puVar6[7] = 0;
    puVar6[8] = 0;
    puVar6[9] = 0;
    puVar6[10] = 0;
  }
  lVar4 = *(longlong *)(param_1 + 400);
  *(undefined8 **)(param_1 + 400) = puVar6;
  if (lVar4 != 0) {
    FUN_1400d3a20(lVar4 + 0x40);
    FUN_1400200e0(lVar4 + 0x28);
    FUN_140004c40(lVar4,0x58);
  }
  **(longlong **)(param_1 + 400) = param_1;
  if (*(longlong *)(param_1 + 0x1e8) != *(longlong *)(param_1 + 0x1f0)) {
    FUN_1400648d0();
    *(undefined8 *)(param_1 + 0x1f0) = *(undefined8 *)(param_1 + 0x1e8);
  }
  if (*(longlong *)(param_1 + 0x200) != *(longlong *)(param_1 + 0x208)) {
    FUN_140020260();
    *(undefined8 *)(param_1 + 0x208) = *(undefined8 *)(param_1 + 0x200);
  }
  _guard_check_icall(param_1);
  return;
}


=== FUN_1400c3680 1400c3680

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c3680(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  uchar auVar4 [8];
  HRESULT HVar5;
  undefined8 uVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  longlong lVar10;
  undefined4 uVar11;
  undefined1 auStack_98 [32];
  uchar local_78 [8];
  uchar auStack_70 [8];
  GUID local_68;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_38;
  longlong *plStack_30;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  uVar6 = FUN_140162b48();
  if ((int)uVar6 != 0) {
    local_78[0] = '\0';
    local_78[1] = '\0';
    local_78[2] = '\0';
    local_78[3] = '\0';
    local_78[4] = '\0';
    local_78[5] = '\0';
    local_78[6] = '\0';
    local_78[7] = '\0';
    auStack_70[0] = '\0';
    auStack_70[1] = '\0';
    auStack_70[2] = '\0';
    auStack_70[3] = '\0';
    auStack_70[4] = '\0';
    auStack_70[5] = '\0';
    auStack_70[6] = '\0';
    auStack_70[7] = '\0';
    HVar5 = CoCreateGuid(&local_68);
    if (HVar5 == 0) {
      local_78[1] = local_68.Data1._2_1_;
      local_78[0] = local_68.Data1._3_1_;
      local_78[2] = local_68.Data1._1_1_;
      local_78[3] = (undefined1)local_68.Data1;
      local_78[4] = local_68.Data2._1_1_;
      local_78[5] = (undefined1)local_68.Data2;
      local_78[6] = local_68.Data3._1_1_;
      local_78[7] = (undefined1)local_68.Data3;
      auStack_70[0] = local_68.Data4[0];
      auStack_70[1] = local_68.Data4[1];
      auStack_70[2] = local_68.Data4[2];
      auStack_70[3] = local_68.Data4[3];
      auStack_70[4] = local_68.Data4[4];
      auStack_70[5] = local_68.Data4[5];
      auStack_70[6] = local_68.Data4[6];
      auStack_70[7] = local_68.Data4[7];
    }
    uVar6 = FUN_140004050(local_78,&local_58);
    uVar6 = FUN_140007b30(&local_38,&DAT_1403933b0,uVar6);
    FUN_140003010(*(longlong *)(param_1 + 0x180) + 0x100,uVar6);
    FUN_140002a40(&local_38);
    uVar11 = FUN_140002a40(&local_58);
    plVar7 = (longlong *)FUN_1400c0ae0(uVar11,local_78,0x15f);
    lVar10 = -1;
    do {
      lVar10 = lVar10 + 1;
    } while (*(short *)(*plVar7 + lVar10 * 2) != 0);
    FUN_14000cf80(*(longlong *)(param_1 + 0x180) + 0x10);
    LOCK();
    piVar1 = (int *)((longlong)local_78 + -8);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(**(longlong **)((longlong)local_78 + -0x18) + 8))();
    }
    puVar8 = (undefined8 *)(*(longlong *)(param_1 + 0x180) + 0x90);
    if ((undefined8 **)puVar8 != &DAT_140406708) {
      puVar9 = &DAT_140406708;
      if (7 < DAT_140406720) {
        puVar9 = DAT_140406708;
      }
      FUN_14000cf80(puVar8,puVar9,DAT_140406718);
    }
    *(undefined4 *)(*(longlong *)(param_1 + 0x180) + 4) = 1;
    local_78 = (uchar  [8])FUN_1400f3188(0x40);
    if (local_78 == (uchar  [8])0x0) {
      plStack_30 = (longlong *)0x0;
    }
    else {
      *(longlong *)local_78 = 0;
      *(longlong *)((longlong)local_78 + 8) = 0;
      *(undefined4 *)((longlong)local_78 + 8) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *(undefined ***)local_78 = std::_Ref_count_obj2<ChuniChartEventBeatChange>::vftable;
      *(longlong *)((longlong)local_78 + 0x10) = 0;
      *(longlong *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      *(undefined4 *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(undefined ***)((longlong)local_78 + 0x10) = ChuniChartEventBeatChange::vftable;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(undefined4 *)((longlong)local_78 + 0x38) = 1;
      plStack_30 = (longlong *)local_78;
    }
    local_38 = plStack_30 + 2;
    lVar10 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar10 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)(plStack_30 + 3) = *(undefined4 *)(lVar10 + 0x418);
    *(undefined4 *)(plStack_30 + 6) = 0;
    *(undefined4 *)((longlong)plStack_30 + 0x34) = 4;
    *(undefined4 *)(plStack_30 + 7) = 4;
    FUN_140048540(*(undefined8 *)(param_1 + 0x180),&local_38);
    local_78 = (uchar  [8])FUN_1400f3188(0x40);
    if (local_78 == (uchar  [8])0x0) {
      plStack_50 = (longlong *)0x0;
    }
    else {
      *(longlong *)local_78 = 0;
      *(longlong *)((longlong)local_78 + 8) = 0;
      *(undefined4 *)((longlong)local_78 + 8) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *(undefined ***)local_78 = std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
      *(longlong *)((longlong)local_78 + 0x10) = 0;
      *(longlong *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      *(undefined4 *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(undefined ***)((longlong)local_78 + 0x10) = ChuniChartEventBPMChange::vftable;
      *(undefined4 *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      plStack_50 = (longlong *)local_78;
    }
    local_58 = plStack_50 + 2;
    lVar10 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar10 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)(plStack_50 + 3) = *(undefined4 *)(lVar10 + 0x418);
    *(undefined4 *)(plStack_50 + 6) = 0;
    plStack_50[7] = 0x405e000000000000;
    FUN_140048430(*(undefined8 *)(param_1 + 0x180),&local_58);
    local_78 = (uchar  [8])FUN_1400f3188(0x40);
    if (local_78 == (uchar  [8])0x0) {
      local_68.Data4[0] = '\0';
      local_68.Data4[1] = '\0';
      local_68.Data4[2] = '\0';
      local_68.Data4[3] = '\0';
      local_68.Data4[4] = '\0';
      local_68.Data4[5] = '\0';
      local_68.Data4[6] = '\0';
      local_68.Data4[7] = '\0';
    }
    else {
      *(longlong *)local_78 = 0;
      *(longlong *)((longlong)local_78 + 8) = 0;
      *(undefined4 *)((longlong)local_78 + 8) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *(undefined ***)local_78 = std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
      *(longlong *)((longlong)local_78 + 0x10) = 0;
      *(longlong *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      *(undefined4 *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(undefined ***)((longlong)local_78 + 0x10) = ChuniChartEventTimeline::vftable;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      local_68.Data4 = local_78;
    }
    local_68._0_8_ = (longlong)local_68.Data4 + 0x10;
    lVar10 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar10 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)((longlong)local_68.Data4 + 0x18) = *(undefined4 *)(lVar10 + 0x418);
    *(undefined4 *)((longlong)local_68.Data4 + 0x34) =
         *(undefined4 *)(*(longlong *)(param_1 + 0x180) + 0x228);
    *(undefined4 *)((longlong)local_68.Data4 + 0x30) = 0;
    *(longlong *)((longlong)local_68.Data4 + 0x38) = 0x3ff0000000000000;
    FUN_140048310(*(undefined8 *)(param_1 + 0x180),&local_68);
    DAT_1404066d4 = 0;
    puVar8 = (undefined8 *)(param_1 + 0x198);
    *(undefined8 *)(param_1 + 0x1a8) = 0;
    if (7 < *(ulonglong *)(param_1 + 0x1b0)) {
      puVar8 = (undefined8 *)*puVar8;
    }
    *(undefined2 *)puVar8 = 0;
    *(undefined1 *)(param_1 + 0x1b8) = 1;
    *(undefined4 *)(param_1 + 0x1c0) = 0;
    *(undefined8 *)(param_1 + 0x1c8) = 0;
    if (*(longlong *)(param_1 + 0x1d0) != *(longlong *)(param_1 + 0x1d8)) {
      *(longlong *)(param_1 + 0x1d8) = *(longlong *)(param_1 + 0x1d0);
    }
    if (*(longlong *)(param_1 + 0x200) != *(longlong *)(param_1 + 0x208)) {
      FUN_140020260();
      *(undefined8 *)(param_1 + 0x208) = *(undefined8 *)(param_1 + 0x200);
    }
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 != (longlong *)0x0) {
      lVar10 = (**(code **)(*plVar7 + 0xe8))(plVar7);
      if (lVar10 != 0) {
        CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
        CMFCToolBarComboBoxButton::SelectItemAll(0x802e,(longlong)DAT_1404066d4);
      }
    }
    auVar4 = local_68.Data4;
    if (local_68.Data4 != (uchar  [8])0x0) {
      LOCK();
      plVar7 = (longlong *)((longlong)local_68.Data4 + 8);
      iVar3 = *(int *)plVar7;
      *(int *)plVar7 = *(int *)plVar7 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (*(code *)**(undefined8 **)local_68.Data4)(local_68.Data4);
        LOCK();
        piVar1 = (int *)((longlong)auVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*(longlong *)auVar4 + 8))(auVar4);
        }
      }
    }
    plVar7 = plStack_50;
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_50 + 1;
      lVar10 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    plVar7 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_30 + 1;
      lVar10 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plStack_30)(plStack_30);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    uVar6 = 1;
  }
  return uVar6;
}


=== FUN_1400c4310 1400c4310

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400c4310(longlong param_1,int param_2)

{
  int *piVar1;
  short *psVar2;
  int iVar3;
  short sVar4;
  short *psVar5;
  longlong *plVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  short *psVar9;
  undefined8 *******pppppppuVar10;
  undefined8 *puVar11;
  longlong lVar12;
  short *psVar13;
  longlong lVar14;
  undefined1 auStack_138 [32];
  longlong local_118 [5];
  undefined8 *******local_f0;
  undefined8 uStack_e8;
  longlong local_e0;
  ulonglong local_d8;
  undefined8 local_d0;
  undefined8 uStack_c8;
  undefined8 local_c0;
  undefined8 local_b8;
  undefined1 local_b0 [32];
  undefined1 local_90 [32];
  undefined8 *******local_70;
  undefined8 uStack_68;
  longlong local_60;
  ulonglong local_58;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined8 local_40;
  undefined8 local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  FUN_1401628bc();
  if (param_2 != 1) {
    if (param_2 != 2) {
      return;
    }
    FUN_1400034a0(&local_50,param_1 + 0x198);
    FUN_140003010(*(longlong *)(param_1 + 0x180) + 0x3f0,&local_50);
    FUN_140002a40(&local_50);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) {
      uVar7 = 0;
    }
    else {
      uVar7 = (**(code **)(*plVar6 + 0xe8))(plVar6);
    }
    uVar7 = FUN_1400e9a50(uVar7);
    lVar12 = -1;
    do {
      lVar12 = lVar12 + 1;
    } while (*(short *)(*(longlong *)(param_1 + 0x48) + lVar12 * 2) != 0);
    local_70 = (undefined8 *******)0x0;
    uStack_68 = 0;
    local_60 = 0;
    local_58 = 0;
    FUN_140003b50(&local_70,*(longlong *)(param_1 + 0x48),lVar12);
    uVar8 = FUN_14000c860(&local_70,local_118 + 1);
    FUN_1400034a0(&local_50,uVar8);
    FUN_140043840(uVar7,&local_50);
    FUN_140002a40(&local_50);
    FUN_140002a40(local_118 + 1);
    FUN_140002a40(&local_70);
    FUN_1400f0690(*(undefined8 *)(param_1 + 400));
    return;
  }
  lVar12 = *(longlong *)(param_1 + 0x180);
  puVar11 = (undefined8 *)(lVar12 + 0x3f0);
  if (7 < *(ulonglong *)(lVar12 + 0x408)) {
    puVar11 = (undefined8 *)*puVar11;
  }
  local_50 = 0;
  uStack_48 = 0;
  local_40 = 0;
  local_38 = 0;
  FUN_140003b50(&local_50,puVar11,*(undefined8 *)(lVar12 + 0x400));
  FUN_140003010(param_1 + 0x198,&local_50);
  FUN_140002a40(&local_50);
  uStack_48 = 0;
  local_40 = 0;
  local_38 = 7;
  local_50 = 0;
  local_70 = (undefined8 *******)0x0;
  uStack_68 = 0;
  local_60 = 0;
  local_58 = 0;
  lVar12 = -1;
  do {
    lVar12 = lVar12 + 1;
  } while (*(short *)(*(longlong *)(param_1 + 0x48) + lVar12 * 2) != 0);
  FUN_140003b50(&local_70);
  if ((local_60 != 0) &&
     (lVar12 = *(longlong *)(param_1 + 0x180), *(longlong *)(lVar12 + 0x130) != 0)) {
    puVar11 = (undefined8 *)(lVar12 + 0x120);
    if (7 < *(ulonglong *)(lVar12 + 0x138)) {
      puVar11 = (undefined8 *)*puVar11;
    }
    local_118[1] = 0;
    local_118[2] = 0;
    local_118[3] = 0;
    local_118[4] = 0;
    FUN_140003b50(local_118 + 1,puVar11);
    pppppppuVar10 = &local_70;
    if (7 < local_58) {
      pppppppuVar10 = local_70;
    }
    local_d0 = 0;
    uStack_c8 = 0;
    local_c0 = 0;
    local_b8 = 0;
    FUN_140003b50(&local_d0,pppppppuVar10,local_60);
    uVar7 = FUN_14000c860(&local_d0,local_b0);
    uVar7 = FUN_14000ce10(local_90,uVar7,local_118 + 1);
    FUN_140003010(&local_50,uVar7);
    FUN_140002a40(local_90);
    FUN_140002a40(local_b0);
    FUN_140002a40(&local_d0);
    FUN_140002a40(local_118 + 1);
  }
  FUN_1400034a0(local_118 + 1,&local_50);
  FUN_14000b2e0(local_118 + 1,param_1 + 0x1c0);
  FUN_140002a40(&local_70);
  FUN_140002a40(&local_50);
  plVar6 = (longlong *)FUN_14010423c();
  if (plVar6 == (longlong *)0x0) {
    lVar12 = 0;
  }
  else {
    lVar12 = (**(code **)(*plVar6 + 0xe8))(plVar6);
    if (lVar12 != 0) {
      (**(code **)(*(longlong *)(lVar12 + 0x7d20) + 0x748))();
      uVar7 = FUN_1400e9a50(lVar12);
      lVar14 = -1;
      do {
        lVar14 = lVar14 + 1;
      } while (*(short *)(*(longlong *)(param_1 + 0x48) + lVar14 * 2) != 0);
      local_50 = 0;
      uStack_48 = 0;
      local_40 = 0;
      local_38 = 0;
      FUN_140003b50(&local_50);
      uVar8 = FUN_14000c860(&local_50,local_b0);
      FUN_1400034a0(local_118 + 1,uVar8);
      FUN_140043840(uVar7,local_118 + 1);
      FUN_140002a40(local_118 + 1);
      FUN_140002a40(local_b0);
      FUN_140002a40(&local_50);
    }
  }
  lVar14 = -1;
  do {
    lVar14 = lVar14 + 1;
  } while (*(short *)(*(longlong *)(param_1 + 0x48) + lVar14 * 2) != 0);
  local_f0 = (undefined8 *******)0x0;
  uStack_e8 = 0;
  local_e0 = 0;
  local_d8 = 0;
  FUN_140003b50(&local_f0);
  pppppppuVar10 = &local_f0;
  if (7 < local_d8) {
    pppppppuVar10 = local_f0;
  }
  psVar2 = (short *)((longlong)pppppppuVar10 + local_e0 * 2);
  psVar9 = (short *)FUN_14000cac0(pppppppuVar10,psVar2);
  psVar13 = psVar2;
  if (psVar9 != psVar2) {
    do {
      psVar5 = psVar2;
      if ((*psVar9 != 0x5c) && (*psVar9 != 0x2f)) break;
      psVar9 = psVar9 + 1;
    } while (psVar9 != psVar2);
    do {
      psVar13 = psVar5;
      if (psVar9 == psVar13) break;
      sVar4 = psVar13[-1];
      if ((sVar4 == 0x5c) || (psVar5 = psVar13 + -1, sVar4 == 0x2f)) break;
    } while( true );
  }
  local_70 = (undefined8 *******)0x0;
  uStack_68 = 0;
  local_60 = 0;
  local_58 = 0;
  FUN_140003b50(&local_70,psVar13,(longlong)psVar2 - (longlong)psVar13 >> 1);
  pppppppuVar10 = &local_70;
  if (7 < local_58) {
    pppppppuVar10 = local_70;
  }
  plVar6 = (longlong *)FUN_140101490();
  if (plVar6 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_118[0] = (**(code **)(*plVar6 + 0x18))(plVar6);
  local_118[0] = local_118[0] + 0x18;
  if (pppppppuVar10 == (undefined8 *******)0x0) {
    lVar14 = 0;
  }
  else {
    if (pppppppuVar10 < (undefined8 *******)0x10000) {
      FUN_140005890(local_118,(ulonglong)pppppppuVar10 & 0xffff);
      goto LAB_1400c47ce;
    }
    lVar14 = -1;
    do {
      lVar14 = lVar14 + 1;
    } while (*(short *)((longlong)pppppppuVar10 + lVar14 * 2) != 0);
  }
  FUN_140005a10(local_118,pppppppuVar10,lVar14);
LAB_1400c47ce:
  FUN_1400d3270(param_1,lVar12,local_118);
  LOCK();
  piVar1 = (int *)(local_118[0] + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(**(longlong **)(local_118[0] + -0x18) + 8))();
  }
  FUN_140002a40(&local_70);
  FUN_140002a40(&local_f0);
  return;
}


=== FUN_1400db0b0 1400db0b0

void FUN_1400db0b0(void)

{
  longlong lVar1;
  
  lVar1 = FUN_1400f3188(0x418);
  if (lVar1 == 0) {
    return;
  }
  FUN_1402d2e00(lVar1,0,0x418);
  FUN_1400db110(lVar1);
  return;
}


=== 140162994 <no function>
=== 1401629a8 <no function>
