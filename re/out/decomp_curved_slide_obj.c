=== FUN_1400e7550 1400e7550

undefined8 * FUN_1400e7550(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(0x70);
  puVar9 = param_1 + 1;
  if (puVar5 == (undefined8 *)0x0) {
    puVar7 = (undefined8 *)0x10;
    *puVar9 = 0;
    *param_1 = 0x10;
    puVar10 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<FloatingObjectCurvedSlide>___cdecl_ChuniChartObject::create<FloatingObjectCurvedSlide>(void)'::`2'::DummyClass>
              ::vftable;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    puVar5[2] = `public:_static_class_std::shared_ptr<FloatingObjectCurvedSlide>___cdecl_ChuniChartObject::create<FloatingObjectCurvedSlide>(void)'
                ::__l2::DummyClass::vftable;
    puVar7 = puVar5 + 2;
    *(undefined4 *)(puVar5 + 3) = 0;
    puVar5[4] = 0;
    puVar5[5] = 0;
    *(undefined4 *)(puVar5 + 6) = 0;
    *(undefined4 *)((longlong)puVar5 + 0x34) = 0x1e0;
    *(undefined4 *)(puVar5 + 7) = 4;
    *(undefined8 *)((longlong)puVar5 + 0x3c) = 0xc;
    *(undefined4 *)((longlong)puVar5 + 0x44) = 0;
    puVar5[9] = 0;
    *(undefined1 *)(puVar5 + 10) = 0;
    puVar5[0xb] = 0;
    puVar5[0xc] = 0;
    puVar5[0xd] = 0;
    *param_1 = puVar7;
    *puVar9 = puVar5;
    if (puVar7 == (undefined8 *)0x0) {
      plVar8 = (longlong *)0x0;
      puVar10 = (undefined8 *)0x0;
      goto LAB_1400e762d;
    }
    puVar10 = puVar7;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar7 = (undefined8 *)*param_1;
    }
  }
  plVar8 = (longlong *)*puVar9;
LAB_1400e762d:
  plVar6 = (longlong *)0x0;
  puVar9 = (undefined8 *)0x0;
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar8 + 0xc) = *(int *)((longlong)plVar8 + 0xc) + 1;
    UNLOCK();
    plVar6 = plVar8;
    puVar9 = puVar10;
  }
  plVar3 = (longlong *)puVar7[3];
  puVar7[2] = puVar9;
  puVar7[3] = plVar6;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))(plVar3);
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar8 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return param_1;
}


=== FUN_1400a0f50 1400a0f50

undefined8 FUN_1400a0f50(undefined8 param_1,ulonglong param_2)

{
  FUN_1400a0f90();
  if ((param_2 & 1) != 0) {
    FUN_140004c40(param_1,0x60);
  }
  return param_1;
}


=== FUN_1400a1130 1400a1130

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a1130(longlong param_1,longlong param_2,int *param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  float fVar4;
  int iVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  int iVar9;
  ulonglong uVar10;
  int *piVar11;
  undefined8 uVar12;
  double dVar13;
  float fVar14;
  double dVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  undefined1 auStack_198 [32];
  undefined8 local_178;
  undefined8 *local_170;
  undefined8 local_168;
  float local_160;
  float local_15c;
  float local_158;
  float local_154;
  int local_150;
  int local_14c;
  int local_148;
  int local_144;
  undefined8 local_140;
  undefined8 local_130;
  undefined8 local_120;
  undefined8 *local_110;
  undefined8 *puStack_108;
  undefined8 *local_100;
  undefined8 *local_f8;
  undefined8 *puStack_f0;
  undefined8 *local_e8;
  longlong local_e0;
  undefined8 *puStack_d8;
  undefined8 *local_d0;
  longlong local_c8;
  undefined8 *puStack_c0;
  undefined8 *local_b8;
  ulonglong local_b0;
  
  local_b0 = DAT_1403f19c0 ^ (ulonglong)auStack_198;
  FUN_1400a2890();
  fVar4 = DAT_140398690;
  dVar13 = DAT_140398678;
  fVar3 = DAT_140398640;
  fVar17 = DAT_14039860c;
  fVar18 = DAT_1403985ec;
  piVar11 = *(int **)(param_1 + 0x48);
  piVar1 = *(int **)(param_1 + 0x50);
  if (piVar11 != piVar1) {
    local_c8 = 0;
    puStack_c0 = (undefined8 *)0x0;
    local_b8 = (undefined8 *)0x0;
    local_f8 = (undefined8 *)0x0;
    puStack_f0 = (undefined8 *)0x0;
    local_e8 = (undefined8 *)0x0;
    local_e0 = 0;
    puStack_d8 = (undefined8 *)0x0;
    local_d0 = (undefined8 *)0x0;
    local_110 = (undefined8 *)0x0;
    puStack_108 = (undefined8 *)0x0;
    local_100 = (undefined8 *)0x0;
    do {
      dVar15 = (double)((float)(piVar11[2] - param_3[0xc]) / (float)param_3[0xe]);
      fVar19 = (float)((dVar13 - dVar15) * (double)param_3[3] + (double)param_3[1] * dVar15);
      iVar9 = param_3[2] - *param_3;
      fVar14 = (float)*param_3;
      fVar16 = ((float)piVar11[1] * fVar17 + (float)*piVar11) * (float)iVar9 * fVar18 + fVar14;
      fVar14 = (float)(iVar9 * *piVar11) * fVar18 + fVar14 + fVar3;
      local_140 = (longlong *)CONCAT44(fVar19,fVar14);
      if (puStack_c0 == local_b8) {
        FUN_140020ea0(&local_c8,puStack_c0,&local_140);
      }
      else {
        local_140 = (longlong *)CONCAT44(fVar19,fVar14);
        *puStack_c0 = local_140;
        puStack_c0 = puStack_c0 + 1;
      }
      fVar14 = ((float)((param_3[2] - *param_3) * (piVar11[1] + *piVar11)) * fVar18 +
               (float)*param_3) - fVar3;
      local_130 = (longlong *)CONCAT44(fVar19,fVar14);
      if (puStack_f0 == local_e8) {
        FUN_140020ea0(&local_f8,puStack_f0,&local_130);
      }
      else {
        local_130 = (longlong *)CONCAT44(fVar19,fVar14);
        *puStack_f0 = local_130;
        puStack_f0 = puStack_f0 + 1;
      }
      fVar14 = fVar16 + fVar4;
      local_120 = CONCAT44(fVar19,fVar14);
      if (puStack_d8 == local_d0) {
        FUN_140020ea0(&local_e0,puStack_d8,&local_120);
      }
      else {
        local_120 = CONCAT44(fVar19,fVar14);
        *puStack_d8 = local_120;
        puStack_d8 = puStack_d8 + 1;
      }
      fVar16 = fVar16 - fVar4;
      local_168 = CONCAT44(fVar19,fVar16);
      if (puStack_108 == local_100) {
        FUN_140020ea0(&local_110,puStack_108,&local_168);
      }
      else {
        local_168 = CONCAT44(fVar19,fVar16);
        *puStack_108 = local_168;
        puStack_108 = puStack_108 + 1;
      }
      piVar11 = piVar11 + 3;
    } while (piVar11 != piVar1);
    FUN_1400202e0(&local_f8,puStack_f0,puStack_c0,(longlong)puStack_c0 - local_c8 >> 3);
    FUN_1400202e0(&local_110,puStack_108,puStack_d8,(longlong)puStack_d8 - local_e0 >> 3);
    dVar15 = (double)((float)(*(int *)(param_1 + 0x20) - param_3[0xc]) / (float)param_3[0xe]);
    fVar17 = (float)((dVar13 - dVar15) * (double)param_3[3] + dVar15 * (double)param_3[1]);
    dVar15 = (double)((float)((*(int *)(param_1 + 0x24) - param_3[0xc]) + *(int *)(param_1 + 0x20))
                     / (float)param_3[0xe]);
    local_154 = (float)((dVar13 - dVar15) * (double)param_3[3] + (double)param_3[1] * dVar15);
    fVar18 = fVar17;
    if (fVar17 < local_154) {
      fVar18 = local_154;
      local_154 = fVar17;
    }
    local_160 = (fVar18 - local_154) * 0.0;
    fVar17 = 0.0 - local_160;
    local_168 = 0x3f800000;
    local_160 = local_160 + 0.0;
    local_15c = (fVar18 - local_154) + 0.0;
    local_158 = fVar17 * 0.0 + 0.0 + 0.0;
    local_154 = fVar17 + 0.0 + local_154;
    FUN_1401070dc(*(undefined8 *)(param_2 + 400),&local_168);
    local_140 = (longlong *)0x0;
    local_130 = (longlong *)0x0;
    lVar6 = FUN_140105a08();
    FUN_140106aec(lVar6,0,0);
    (**(code **)(**(longlong **)(lVar6 + 0x18) + 0x50))(*(longlong **)(lVar6 + 0x18),&local_140);
    (**(code **)(*local_140 + 0x88))(local_140,&local_130);
    (**(code **)(*local_130 + 0x28))(local_130,*local_f8,0);
    (**(code **)(*local_130 + 0x30))
              (local_130,local_f8 + 1,(int)((longlong)puStack_f0 - (longlong)local_f8 >> 3) + -1);
    (**(code **)(*local_130 + 0x40))(local_130,1);
    (**(code **)(*local_130 + 0x48))();
    plVar2 = *(longlong **)(*(longlong *)(param_2 + 0x28) + 8);
    (**(code **)(*plVar2 + 0xb8))
              (plVar2,local_140,*(undefined8 *)(*(longlong *)(param_2 + 400) + 0x70),0);
    plVar2 = *(longlong **)(*(longlong *)(param_2 + 0x28) + 8);
    local_178 = 0;
    (**(code **)(*plVar2 + 0xb0))
              (plVar2,local_140,*(undefined8 *)(*(longlong *)(param_2 + 0x108) + 0x28));
    if (local_130 != (longlong *)0x0) {
      (**(code **)(*local_130 + 0x10))();
    }
    if (local_140 != (longlong *)0x0) {
      (**(code **)(*local_140 + 0x10))();
    }
    local_140 = (longlong *)0x0;
    local_130 = (longlong *)0x0;
    lVar6 = FUN_140105a08();
    FUN_140106aec(lVar6,0,0);
    (**(code **)(**(longlong **)(lVar6 + 0x18) + 0x50))(*(longlong **)(lVar6 + 0x18),&local_140);
    (**(code **)(*local_140 + 0x88))(local_140,&local_130);
    (**(code **)(*local_130 + 0x28))(local_130,*local_110,0);
    (**(code **)(*local_130 + 0x30))
              (local_130,local_110 + 1,(int)((longlong)puStack_108 - (longlong)local_110 >> 3) + -1)
    ;
    (**(code **)(*local_130 + 0x40))(local_130,1);
    (**(code **)(*local_130 + 0x48))();
    plVar2 = *(longlong **)(*(longlong *)(param_2 + 0x28) + 8);
    (**(code **)(*plVar2 + 0xb8))
              (plVar2,local_140,*(undefined8 *)(*(longlong *)(param_2 + 0x170) + 0x28),0);
    if (local_130 != (longlong *)0x0) {
      (**(code **)(*local_130 + 0x10))();
    }
    if (local_140 != (longlong *)0x0) {
      (**(code **)(*local_140 + 0x10))();
    }
    iVar9 = *param_3;
    iVar5 = (param_3[2] - iVar9) * *(int *)(param_1 + 0x30);
    iVar5 = iVar9 + -5 + ((int)(iVar5 + (iVar5 >> 0x1f & 0xfU)) >> 4);
    dVar15 = (double)(*(int *)(param_1 + 0x20) - param_3[0xc]) / (double)param_3[0xe];
    dVar15 = (double)FUN_1402a8ee4(iVar9,(dVar13 - dVar15) * (double)param_3[3] +
                                         (double)param_3[1] * dVar15);
    local_14c = (int)dVar15 + -5;
    local_148 = iVar5 + 10;
    local_144 = (int)dVar15 + 5;
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0x278);
    local_150 = iVar5;
    FUN_14010504c(&local_168,&local_150);
    FUN_14010696c(uVar12,&local_168,uVar8);
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0xd8);
    FUN_14010504c(&local_168,&local_150);
    local_178 = 0;
    FUN_14010678c(uVar12,&local_168,uVar8);
    iVar5 = param_3[2] - *param_3;
    iVar9 = (*(int *)(param_1 + 0x28) + *(int *)(param_1 + 0x30)) * iVar5;
    iVar9 = *param_3 + -5 + ((int)(iVar9 + (iVar9 >> 0x1f & 0xfU)) >> 4);
    dVar15 = (double)(*(int *)(param_1 + 0x20) - param_3[0xc]) / (double)param_3[0xe];
    dVar15 = (double)FUN_1402a8ee4(iVar5,(dVar13 - dVar15) * (double)param_3[3] +
                                         (double)param_3[1] * dVar15);
    local_14c = (int)dVar15 + -5;
    local_148 = iVar9 + 10;
    local_144 = (int)dVar15 + 5;
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0x278);
    local_150 = iVar9;
    uVar7 = FUN_140105020(&local_140);
    local_168 = CONCAT44((local_144 + local_14c) / 2,(local_148 + local_150) / 2);
    FUN_140105004(&local_120,&local_168);
    uVar7 = FUN_140104ecc(&local_130,&local_120,uVar7);
    FUN_140106914(uVar12,uVar7,uVar8);
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0xd8);
    uVar7 = FUN_140105020(&local_140);
    local_168 = CONCAT44((local_144 + local_14c) / 2,(local_148 + local_150) / 2);
    FUN_140105004(&local_120,&local_168);
    uVar7 = FUN_140104ecc(&local_130,&local_120,uVar7);
    local_178 = 0;
    FUN_1401066a0(uVar12,uVar7,uVar8);
    iVar5 = param_3[2] - *param_3;
    iVar9 = (*(int *)(param_1 + 0x2c) + *(int *)(param_1 + 0x30)) * iVar5;
    iVar9 = *param_3 + -5 + ((int)(iVar9 + (iVar9 >> 0x1f & 0xfU)) >> 4);
    dVar15 = (double)((*(int *)(param_1 + 0x24) + *(int *)(param_1 + 0x20)) - param_3[0xc]) /
             (double)param_3[0xe];
    dVar15 = (double)FUN_1402a8ee4(iVar5,(dVar13 - dVar15) * (double)param_3[3] +
                                         (double)param_3[1] * dVar15);
    local_14c = (int)dVar15 + -5;
    local_148 = iVar9 + 10;
    local_144 = (int)dVar15 + 5;
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0x278);
    local_150 = iVar9;
    FUN_14010504c(&local_168,&local_150);
    FUN_14010696c(uVar12,&local_168,uVar8);
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0xd8);
    FUN_14010504c(&local_168,&local_150);
    local_178 = 0;
    FUN_14010678c(uVar12,&local_168,uVar8);
    iVar9 = *param_3;
    iVar5 = (param_3[2] - iVar9) * *(int *)(param_1 + 0x30);
    iVar5 = iVar9 + -5 + ((int)(iVar5 + (iVar5 >> 0x1f & 0xfU)) >> 4);
    dVar15 = (double)(*(int *)(param_1 + 0x20) - param_3[0xc]) / (double)param_3[0xe];
    dVar15 = (double)FUN_1402a8ee4(iVar9,(dVar13 - dVar15) * (double)param_3[3] +
                                         (double)param_3[1] * dVar15);
    local_14c = (int)dVar15 + 9;
    local_148 = iVar5 + 0x18;
    local_144 = (int)dVar15 + 0x21;
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0x288);
    local_150 = iVar5;
    FUN_14010504c(&local_168,&local_150);
    FUN_14010696c(uVar12,&local_168,uVar8);
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    if (*(char *)(param_1 + 0x34) == '\0') {
      uVar8 = *(undefined8 *)(param_2 + 0x298);
    }
    else {
      uVar8 = *(undefined8 *)(param_2 + 0x110);
      FUN_14010504c(&local_168,&local_150);
      FUN_14010696c(uVar12,&local_168,uVar8);
      uVar12 = *(undefined8 *)(param_2 + 0x28);
      uVar8 = *(undefined8 *)(param_2 + 0x108);
    }
    FUN_14010504c(&local_168,&local_150);
    local_178 = 0;
    FUN_14010678c(uVar12,&local_168,uVar8);
    uVar12 = DAT_140402648;
    if (*(longlong *)(param_2 + 0x40) != 0) {
      uVar8 = FUN_140146af8();
      FUN_140146ac4(uVar8,0x804b,0);
      iVar9 = (local_144 + local_14c) / 2;
      iVar5 = (local_148 + local_150) / 2;
      local_178._0_4_ = (float)(int)((ulonglong)uVar12 >> 0x20);
      FUN_140105084(&local_120);
      uVar12 = *(undefined8 *)(param_2 + 0x28);
      local_15c = (float)(iVar9 + 7);
      local_160 = (float)(iVar5 + 8);
      local_168 = CONCAT44(iVar9 + -8,iVar5 + -8);
      FUN_14010504c(&local_140,&local_168);
      local_170 = &local_120;
      local_178 = CONCAT44(local_178._4_4_,1);
      FUN_140106624(uVar12,*(undefined8 *)(param_2 + 0x40),&local_140);
    }
    iVar9 = (param_3[2] - *param_3) * *(int *)(param_1 + 0x30);
    iVar9 = ((int)((iVar9 >> 0x1f & 0xfU) + iVar9) >> 4) + *param_3;
    dVar15 = (double)(*(int *)(param_1 + 0x20) - param_3[0xc]) / (double)param_3[0xe];
    dVar13 = (double)FUN_1402a8ee4((double)param_3[3] * (dVar13 - dVar15) +
                                   (double)param_3[1] * dVar15);
    local_14c = (int)dVar13 + 9;
    local_150 = iVar9 + 0x19;
    local_148 = iVar9 + 0x31;
    local_144 = (int)dVar13 + 0x21;
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    uVar8 = *(undefined8 *)(param_2 + 0x288);
    FUN_14010504c(&local_168,&local_150);
    FUN_14010696c(uVar12,&local_168,uVar8);
    uVar12 = *(undefined8 *)(param_2 + 0x28);
    if (*(char *)(param_1 + 0x35) == '\0') {
      uVar8 = *(undefined8 *)(param_2 + 0x298);
    }
    else {
      uVar8 = *(undefined8 *)(param_2 + 0x110);
      FUN_14010504c(&local_168,&local_150);
      FUN_14010696c(uVar12,&local_168,uVar8);
      uVar12 = *(undefined8 *)(param_2 + 0x28);
      uVar8 = *(undefined8 *)(param_2 + 0x108);
    }
    FUN_14010504c(&local_168,&local_150);
    local_178 = 0;
    FUN_14010678c(uVar12,&local_168,uVar8);
    uVar12 = DAT_140402648;
    if (*(longlong *)(param_2 + 0x40) != 0) {
      uVar8 = FUN_140146af8();
      FUN_140146ac4(uVar8,0x804c,0);
      iVar9 = (local_144 + local_14c) / 2;
      iVar5 = (local_148 + local_150) / 2;
      local_178._0_4_ = (float)(int)((ulonglong)uVar12 >> 0x20);
      FUN_140105084(&local_120);
      uVar12 = *(undefined8 *)(param_2 + 0x28);
      local_15c = (float)(iVar9 + 7);
      local_160 = (float)(iVar5 + 8);
      local_168 = CONCAT44(iVar9 + -8,iVar5 + -8);
      FUN_14010504c(&local_140,&local_168);
      local_170 = &local_120;
      local_178 = CONCAT44(local_178._4_4_,1);
      FUN_140106624(uVar12,*(undefined8 *)(param_2 + 0x40),&local_140);
    }
    if (local_110 != (undefined8 *)0x0) {
      uVar10 = ((longlong)local_100 - (longlong)local_110 >> 3) * 8;
      if (0xfff < uVar10) {
        if (0x1f < (ulonglong)((longlong)local_110 + (-8 - local_110[-1]))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(local_110[-1],uVar10 + 0x27);
        }
      }
      FUN_140004c40();
      local_110 = (undefined8 *)0x0;
      puStack_108 = (undefined8 *)0x0;
      local_100 = (undefined8 *)0x0;
    }
    if (local_e0 != 0) {
      uVar10 = ((longlong)local_d0 - local_e0 >> 3) * 8;
      if (0xfff < uVar10) {
        if (0x1f < (local_e0 - *(longlong *)(local_e0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(*(longlong *)(local_e0 + -8),uVar10 + 0x27);
        }
      }
      FUN_140004c40();
      local_e0 = 0;
      puStack_d8 = (undefined8 *)0x0;
      local_d0 = (undefined8 *)0x0;
    }
    if (local_f8 != (undefined8 *)0x0) {
      uVar10 = ((longlong)local_e8 - (longlong)local_f8 >> 3) * 8;
      if (0xfff < uVar10) {
        if (0x1f < (ulonglong)((longlong)local_f8 + (-8 - local_f8[-1]))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(local_f8[-1],uVar10 + 0x27);
        }
      }
      FUN_140004c40();
      local_f8 = (undefined8 *)0x0;
      puStack_f0 = (undefined8 *)0x0;
      local_e8 = (undefined8 *)0x0;
    }
    if (local_c8 != 0) {
      uVar10 = (longlong)local_b8 - local_c8 & 0xfffffffffffffff8;
      if (0xfff < uVar10) {
        if (0x1f < (local_c8 - *(longlong *)(local_c8 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(*(longlong *)(local_c8 + -8),uVar10 + 0x27);
        }
      }
      FUN_140004c40();
    }
  }
  return;
}


=== FUN_1400a2020 1400a2020

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400a2020(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5)

{
  longlong *plVar1;
  int *piVar2;
  longlong lVar3;
  int iVar4;
  BOOL BVar5;
  undefined8 uVar6;
  ulonglong uVar7;
  undefined8 *puVar8;
  undefined4 extraout_var;
  POINT pt;
  double dVar9;
  double dVar10;
  undefined1 auStack_a8 [32];
  undefined1 local_88 [8];
  longlong *local_80;
  RECT local_78;
  ulonglong local_68;
  
  dVar9 = DAT_140398678;
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  iVar4 = (param_2[2] - *param_2) * *(int *)(param_1 + 0x30);
  iVar4 = *param_2 + -5 + ((int)(iVar4 + (iVar4 >> 0x1f & 0xfU)) >> 4);
  dVar10 = (double)(*(int *)(param_1 + 0x20) - param_2[0xc]) / (double)param_2[0xe];
  dVar10 = (double)FUN_1402a8ee4((DAT_140398678 - dVar10) * (double)param_2[3] +
                                 (double)param_2[1] * dVar10);
  pt.y = param_5;
  pt.x = param_4;
  local_78.top = (int)dVar10 + -5;
  local_78.left = iVar4;
  local_78.bottom = (int)dVar10 + 5;
  local_78.right = iVar4 + 10;
  BVar5 = PtInRect(&local_78,pt);
  if (BVar5 == 0) {
    iVar4 = (*(int *)(param_1 + 0x28) + *(int *)(param_1 + 0x30)) * (param_2[2] - *param_2);
    iVar4 = *param_2 + -5 + ((int)(iVar4 + (iVar4 >> 0x1f & 0xfU)) >> 4);
    dVar10 = (double)(*(int *)(param_1 + 0x20) - param_2[0xc]) / (double)param_2[0xe];
    dVar10 = (double)FUN_1402a8ee4((dVar9 - dVar10) * (double)param_2[3] +
                                   (double)param_2[1] * dVar10);
    local_78.top = (int)dVar10 + -5;
    local_78.left = iVar4;
    local_78.bottom = (int)dVar10 + 5;
    local_78.right = iVar4 + 10;
    BVar5 = PtInRect(&local_78,pt);
    if (BVar5 == 0) {
      puVar8 = (undefined8 *)FUN_1400a2e30(param_1,local_88,param_2);
      local_78._0_8_ = *puVar8;
      local_78._8_8_ = puVar8[1];
      BVar5 = PtInRect(&local_78,pt);
      if (BVar5 == 0) {
        iVar4 = (param_2[2] - *param_2) * *(int *)(param_1 + 0x30);
        iVar4 = *param_2 + -5 + ((int)(iVar4 + (iVar4 >> 0x1f & 0xfU)) >> 4);
        dVar10 = (double)(*(int *)(param_1 + 0x20) - param_2[0xc]) / (double)param_2[0xe];
        dVar10 = (double)FUN_1402a8ee4((dVar9 - dVar10) * (double)param_2[3] +
                                       (double)param_2[1] * dVar10);
        local_78.top = (int)dVar10 + 9;
        local_78.left = iVar4;
        local_78.bottom = (int)dVar10 + 0x21;
        local_78.right = iVar4 + 0x18;
        BVar5 = PtInRect(&local_78,pt);
        if (BVar5 == 0) {
          iVar4 = (param_2[2] - *param_2) * *(int *)(param_1 + 0x30);
          iVar4 = ((int)((iVar4 >> 0x1f & 0xfU) + iVar4) >> 4) + *param_2;
          dVar10 = (double)(*(int *)(param_1 + 0x20) - param_2[0xc]) / (double)param_2[0xe];
          dVar9 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar9 - dVar10) +
                                        (double)param_2[1] * dVar10);
          local_78.top = (int)dVar9 + 9;
          local_78.left = iVar4 + 0x19;
          local_78.bottom = (int)dVar9 + 0x21;
          local_78.right = iVar4 + 0x31;
          BVar5 = PtInRect(&local_78,pt);
          if (BVar5 == 0) {
            uVar7 = CONCAT44(extraout_var,BVar5) & 0xffffffffffffff00;
          }
          else {
            *param_3 = 1;
            uVar6 = FUN_1400a2ee0(param_1,local_88);
            FUN_140004910(param_3 + 0x50,uVar6);
            if (local_80 != (longlong *)0x0) {
              LOCK();
              plVar1 = local_80 + 1;
              lVar3 = *plVar1;
              *(int *)plVar1 = (int)*plVar1 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*local_80)(local_80);
                LOCK();
                piVar2 = (int *)((longlong)local_80 + 0xc);
                iVar4 = *piVar2;
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  (**(code **)(*local_80 + 8))(local_80);
                }
              }
            }
            *(undefined4 *)(param_3 + 0x48) = 0x1a;
            *(int *)(param_3 + 0x40) = param_4 - local_78.left;
            *(float *)(param_3 + 0x38) =
                 ((float)param_4 - (float)local_78.left) /
                 ((float)local_78.right - (float)local_78.left);
            uVar7 = CONCAT71((uint7)local_78.top._1_3_,1);
            *(int *)(param_3 + 0x44) = param_5 - local_78.top;
            *(float *)(param_3 + 0x3c) =
                 ((float)param_5 - (float)local_78.top) /
                 ((float)local_78.bottom - (float)local_78.top);
          }
        }
        else {
          *param_3 = 1;
          uVar6 = FUN_1400a2ee0(param_1,local_88);
          FUN_140004910(param_3 + 0x50,uVar6);
          if (local_80 != (longlong *)0x0) {
            LOCK();
            plVar1 = local_80 + 1;
            lVar3 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar3 == 1) {
              (**(code **)*local_80)(local_80);
              LOCK();
              piVar2 = (int *)((longlong)local_80 + 0xc);
              iVar4 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*local_80 + 8))(local_80);
              }
            }
          }
          *(undefined4 *)(param_3 + 0x48) = 0x19;
          *(int *)(param_3 + 0x40) = param_4 - local_78.left;
          *(float *)(param_3 + 0x38) =
               ((float)param_4 - (float)local_78.left) /
               ((float)local_78.right - (float)local_78.left);
          uVar7 = CONCAT71((uint7)local_78.top._1_3_,1);
          *(int *)(param_3 + 0x44) = param_5 - local_78.top;
          *(float *)(param_3 + 0x3c) =
               ((float)param_5 - (float)local_78.top) /
               ((float)local_78.bottom - (float)local_78.top);
        }
      }
      else {
        *param_3 = 1;
        uVar6 = FUN_1400a2ee0(param_1,local_88);
        FUN_140004910(param_3 + 0x50,uVar6);
        if (local_80 != (longlong *)0x0) {
          LOCK();
          plVar1 = local_80 + 1;
          lVar3 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar3 == 1) {
            (**(code **)*local_80)(local_80);
            LOCK();
            piVar2 = (int *)((longlong)local_80 + 0xc);
            iVar4 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*local_80 + 8))(local_80);
            }
          }
        }
        *(undefined4 *)(param_3 + 0x48) = 0x18;
        *(int *)(param_3 + 0x40) = param_4 - local_78.left;
        *(float *)(param_3 + 0x38) =
             ((float)param_4 - (float)local_78.left) /
             ((float)local_78.right - (float)local_78.left);
        uVar7 = CONCAT71((uint7)local_78.top._1_3_,1);
        *(int *)(param_3 + 0x44) = param_5 - local_78.top;
        *(float *)(param_3 + 0x3c) =
             ((float)param_5 - (float)local_78.top) / ((float)local_78.bottom - (float)local_78.top)
        ;
      }
    }
    else {
      *param_3 = 1;
      uVar6 = FUN_1400a2ee0();
      FUN_140004910(param_3 + 0x50,uVar6);
      if (local_80 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_80 + 1;
        lVar3 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*local_80)(local_80);
          LOCK();
          piVar2 = (int *)((longlong)local_80 + 0xc);
          iVar4 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*local_80 + 8))(local_80);
          }
        }
      }
      *(undefined4 *)(param_3 + 0x48) = 0x17;
      *(int *)(param_3 + 0x40) = param_4 - local_78.left;
      *(float *)(param_3 + 0x38) =
           ((float)param_4 - (float)local_78.left) / ((float)local_78.right - (float)local_78.left);
      uVar7 = CONCAT71((uint7)local_78.top._1_3_,1);
      *(int *)(param_3 + 0x44) = param_5 - local_78.top;
      *(float *)(param_3 + 0x3c) =
           ((float)param_5 - (float)local_78.top) / ((float)local_78.bottom - (float)local_78.top);
    }
  }
  else {
    *param_3 = 1;
    uVar6 = FUN_1400a2ee0(param_1,local_88);
    FUN_140004910(param_3 + 0x50,uVar6);
    if (local_80 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_80 + 1;
      lVar3 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*local_80)(local_80);
        LOCK();
        piVar2 = (int *)((longlong)local_80 + 0xc);
        iVar4 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*local_80 + 8))(local_80);
        }
      }
    }
    *(undefined4 *)(param_3 + 0x48) = 0x16;
    *(int *)(param_3 + 0x40) = param_4 - local_78.left;
    *(float *)(param_3 + 0x38) =
         ((float)param_4 - (float)local_78.left) / ((float)local_78.right - (float)local_78.left);
    uVar7 = CONCAT71((uint7)local_78.top._1_3_,1);
    *(int *)(param_3 + 0x44) = param_5 - local_78.top;
    *(float *)(param_3 + 0x3c) =
         ((float)param_5 - (float)local_78.top) / ((float)local_78.bottom - (float)local_78.top);
  }
  return uVar7;
}


=== FUN_1400a2760 1400a2760

void FUN_1400a2760(longlong param_1,longlong param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined1 local_18 [8];
  longlong *local_10;
  
  if ((param_3 != 0) && (param_2 != 0)) {
    lVar4 = *(longlong *)(param_2 + 400);
    if ((*(int *)(lVar4 + 0x10) < 1) && (*(longlong *)(lVar4 + 0x28) != *(longlong *)(lVar4 + 0x30))
       ) {
      FUN_140020260();
      *(undefined8 *)(lVar4 + 0x30) = *(undefined8 *)(lVar4 + 0x28);
    }
    *(int *)(lVar4 + 0x10) = *(int *)(lVar4 + 0x10) + 1;
    if (*(longlong *)(param_3 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_3 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar5 = *(longlong **)(param_3 + 0x100);
    FUN_1400c5a30(param_2,local_18,param_1 + 0x48,
                  **(undefined4 **)(*(longlong *)(param_3 + 0xf8) + 0x130),0);
    if (local_10 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_10 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_10)(local_10);
        LOCK();
        piVar1 = (int *)((longlong)local_10 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*local_10 + 8))(local_10);
        }
      }
    }
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar5 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar1 = (int *)((longlong)plVar5 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
    FUN_1400cfeb0(param_2);
  }
  return;
}


